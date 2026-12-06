use std::collections::HashMap;

use actix_web::{HttpRequest, get, post, web};
use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHasher};
use chrono::{Duration, Utc};
use eyre::eyre;
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::SeedableRng;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use xredis::RedisPool;
use zxcvbn::Score;

use crate::database::{PgPool, PgTransaction};
use crate::database::models::flow_item::DBFlow;
use crate::database::models::notification_item::DBNotification;
use crate::database::models::{
    DBProject, DBProjectId, DBReportId, DBUser, DBUserId, generate_user_id,
};
use crate::env::ENV;
use crate::models::ids::{ProjectId, ReportId};
use crate::models::notifications::NotificationBody;
use crate::models::projects::ProjectStatus;
use crate::models::users::{Badges, Role};
use crate::queue::email::EmailQueue;
use crate::routes::ApiError;
use crate::routes::internal::flows::{
    ensure_email_is_usable, send_verify_email,
};
use crate::routes::internal::session::{AuthSession, issue_auth_sessions};
use crate::util::error::Context;
use crate::util::guards::vt_plugin_key_guard;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/vt")
            .service(register_account)
            .service(sync_account)
            .service(claim_info)
            .service(claim_account)
            .service(game_notifications)
            .service(staff_alerts),
    );
}

/// How long a player has to open their link and finish setting up their account.
const CLAIM_LINK_EXPIRY_MINUTES: i64 = 30;

/// A Minecraft player's details, sent by the server's plugin.
#[derive(Deserialize, utoipa::ToSchema)]
pub struct PlayerAccount {
    /// Minecraft UUID of the player.
    #[schema(value_type = String)]
    pub uuid: Uuid,
    /// Current Minecraft username of the player.
    pub username: String,
    /// LuckPerms primary group of the player, shown as their rank on the website.
    pub rank: String,
    /// Discord user ID linked to the player, if any.
    pub discord_id: Option<String>,
}

/// [`PlayerAccount`] after validation, with the role its rank maps to.
struct PlayerDetails {
    uuid: Uuid,
    username: String,
    rank: String,
    role: String,
    discord_id: Option<i64>,
}

impl PlayerAccount {
    fn into_details(self) -> Result<PlayerDetails, ApiError> {
        if !is_valid_minecraft_username(&self.username) {
            return Err(ApiError::Request(eyre!("invalid minecraft username")));
        }
        let rank = self.rank.trim().to_lowercase();
        if rank.is_empty() || rank.len() > 32 {
            return Err(ApiError::Request(eyre!("invalid rank")));
        }
        let discord_id = self
            .discord_id
            .map(|id| id.parse::<i64>())
            .transpose()
            .wrap_request_err("invalid discord id")?;

        Ok(PlayerDetails {
            uuid: self.uuid,
            username: self.username,
            role: role_for_rank(&rank).to_string(),
            rank,
            discord_id,
        })
    }
}

#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RegisterStatus {
    /// A new account was created.
    Created,
    /// The account exists, but its email and password were never set.
    Pending,
    /// The account is fully set up; only its rank and details were updated.
    Registered,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct RegisterAccountResponse {
    pub status: RegisterStatus,
    /// One-time link to set the account's email and password, if it still needs one.
    pub link: Option<String>,
}

/// Labrinth role for a Vanilla Tyme rank. The rank itself is only displayed.
fn role_for_rank(rank: &str) -> Role {
    match rank {
        "dev" | "developer" => Role::Admin,
        "admin" | "moderator" => Role::Moderator,
        _ => Role::Developer,
    }
}

fn is_valid_minecraft_username(username: &str) -> bool {
    (3..=16).contains(&username.len())
        && username
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// A website account already linked to a Minecraft player.
struct LinkedAccount {
    id: DBUserId,
    username: String,
    has_password: bool,
}

async fn find_linked_account(
    uuid: Uuid,
    transaction: &mut PgTransaction<'_>,
) -> Result<Option<LinkedAccount>, ApiError> {
    let account = sqlx::query!(
        r#"
        SELECT id, username, password IS NOT NULL AS "has_password!"
        FROM users
        WHERE minecraft_uuid = $1
        "#,
        uuid,
    )
    .fetch_optional(&mut *transaction)
    .await
    .wrap_internal_err("fetching account by minecraft uuid")?;

    Ok(account.map(|account| LinkedAccount {
        id: DBUserId(account.id),
        username: account.username,
        has_password: account.has_password,
    }))
}

/// Brings a linked account up to date with the player's latest details. The
/// username only changes if the new one isn't taken by another account.
async fn update_linked_account(
    account: &LinkedAccount,
    details: &PlayerDetails,
    transaction: &mut PgTransaction<'_>,
    redis: &RedisPool,
) -> Result<(), ApiError> {
    let username_free = account.username.eq_ignore_ascii_case(&details.username)
        || DBUser::get(&details.username, &mut *transaction, redis)
            .await
            .wrap_internal_err("checking if username is taken")?
            .is_none();

    sqlx::query!(
        "
        UPDATE users
        SET
            username = CASE WHEN $2 THEN $3 ELSE username END,
            rank = $4,
            role = $5,
            discord_id = COALESCE($6, discord_id)
        WHERE id = $1
        ",
        account.id as DBUserId,
        username_free,
        details.username,
        details.rank,
        details.role,
        details.discord_id,
    )
    .execute(&mut *transaction)
    .await
    .wrap_internal_err("updating account from minecraft")?;

    Ok(())
}

/// Create or update the website account of a Minecraft player.
#[utoipa::path(
	context_path = "/vt",
	tag = "vt",
	responses((status = OK, body = RegisterAccountResponse))
)]
#[post("/accounts", guard = "vt_plugin_key_guard")]
pub async fn register_account(
    pool: web::Data<PgPool>,
    redis: web::Data<RedisPool>,
    body: web::Json<PlayerAccount>,
) -> Result<web::Json<RegisterAccountResponse>, ApiError> {
    let details = body.into_inner().into_details()?;

    let mut transaction = pool
        .begin()
        .await
        .wrap_internal_err("starting database transaction")?;

    let (user_id, status, old_username) = if let Some(account) =
        find_linked_account(details.uuid, &mut transaction).await?
    {
        update_linked_account(&account, &details, &mut transaction, &redis)
            .await?;

        let status = if account.has_password {
            RegisterStatus::Registered
        } else {
            RegisterStatus::Pending
        };
        (account.id, status, Some(account.username))
    } else {
        if DBUser::get(&details.username, &mut transaction, &redis)
            .await
            .wrap_internal_err("checking if username is taken")?
            .is_some()
        {
            return Err(ApiError::Request(eyre!(
                "username `{}` is already used by another account",
                details.username
            )));
        }

        let user_id = generate_user_id(&mut transaction)
            .await
            .wrap_internal_err("generating user ID")?;

        DBUser {
            id: user_id,
            github_id: None,
            discord_id: details.discord_id,
            gitlab_id: None,
            google_id: None,
            steam_id: None,
            microsoft_id: None,
            password: None,
            paypal_id: None,
            paypal_country: None,
            paypal_email: None,
            venmo_handle: None,
            stripe_customer_id: None,
            totp_secret: None,
            username: details.username.clone(),
            email: None,
            email_verified: false,
            avatar_url: Some(format!(
                "https://minotar.net/helm/{}/128.png",
                details.uuid
            )),
            raw_avatar_url: None,
            bio: None,
            created: Utc::now(),
            role: details.role.clone(),
            badges: Badges::default(),
            campaign_pride_26: None,
            allow_friend_requests: true,
            is_subscribed_to_newsletter: false,
            eligibility_verified_at: None,
            lock: None,
            minecraft_uuid: Some(details.uuid),
            rank: Some(details.rank.clone()),
        }
        .insert(&mut transaction)
        .await
        .wrap_internal_err("inserting account from minecraft")?;

        (user_id, RegisterStatus::Created, None)
    };

    transaction
        .commit()
        .await
        .wrap_internal_err("committing database transaction")?;

    DBUser::clear_caches(
        &[(user_id, old_username), (user_id, Some(details.username))],
        &redis,
    )
    .await
    .wrap_internal_err("clearing cached account")?;

    let link = if matches!(status, RegisterStatus::Registered) {
        None
    } else {
        let flow = DBFlow::ClaimAccount { user_id }
            .insert(Duration::minutes(CLAIM_LINK_EXPIRY_MINUTES), &redis)
            .await
            .wrap_internal_err("creating account claim link")?;
        Some(format!("{}/auth/claim?flow={flow}", ENV.SITE_URL))
    };

    Ok(web::Json(RegisterAccountResponse { status, link }))
}

/// Update the website account of a Minecraft player, if they have one. Never
/// creates an account; called whenever a player joins or their rank changes.
#[utoipa::path(
	context_path = "/vt",
	tag = "vt",
	responses(
		(status = OK, description = "Account updated"),
		(status = NOT_FOUND, description = "The player has no website account")
	)
)]
#[post("/accounts/sync", guard = "vt_plugin_key_guard")]
pub async fn sync_account(
    pool: web::Data<PgPool>,
    redis: web::Data<RedisPool>,
    body: web::Json<PlayerAccount>,
) -> Result<(), ApiError> {
    let details = body.into_inner().into_details()?;

    let mut transaction = pool
        .begin()
        .await
        .wrap_internal_err("starting database transaction")?;

    let Some(account) =
        find_linked_account(details.uuid, &mut transaction).await?
    else {
        return Err(ApiError::NotFound(eyre!(
            "no website account is linked to this player"
        )));
    };

    update_linked_account(&account, &details, &mut transaction, &redis)
        .await?;

    transaction
        .commit()
        .await
        .wrap_internal_err("committing database transaction")?;

    DBUser::clear_caches(
        &[
            (account.id, Some(account.username)),
            (account.id, Some(details.username)),
        ],
        &redis,
    )
    .await
    .wrap_internal_err("clearing cached account")?;

    Ok(())
}

/// The account that is still waiting to be claimed through `flow`.
async fn claimable_account(
    flow: &str,
    pool: &PgPool,
    redis: &RedisPool,
) -> Result<DBUser, ApiError> {
    let Some(DBFlow::ClaimAccount { user_id }) = DBFlow::get(flow, redis)
        .await
        .wrap_internal_err("fetching account claim link")?
    else {
        return Err(ApiError::Request(eyre!(
            "this link is invalid or has expired, run /register in-game for a new one"
        )));
    };

    let user = DBUser::get_id(user_id, pool, redis)
        .await
        .wrap_internal_err("fetching account")?
        .wrap_request_err("this account no longer exists")?;
    if user.password.is_some() {
        return Err(ApiError::Request(eyre!(
            "this account is already set up, log in instead"
        )));
    }

    Ok(user)
}

/// Who a claim link belongs to, shown before the player sets their email and password.
#[derive(Serialize, utoipa::ToSchema)]
pub struct ClaimInfo {
    pub username: String,
    pub avatar_url: Option<String>,
}

/// Get the account a claim link belongs to.
#[utoipa::path(
	context_path = "/vt",
	tag = "vt",
	responses((status = OK, body = ClaimInfo))
)]
#[get("/claim/{flow}")]
pub async fn claim_info(
    pool: web::Data<PgPool>,
    redis: web::Data<RedisPool>,
    info: web::Path<(String,)>,
) -> Result<web::Json<ClaimInfo>, ApiError> {
    let user = claimable_account(&info.into_inner().0, &pool, &redis).await?;

    Ok(web::Json(ClaimInfo {
        username: user.username,
        avatar_url: user.avatar_url,
    }))
}

/// Finishing an account created from the Minecraft server.
#[derive(Deserialize, utoipa::ToSchema)]
pub struct ClaimAccount {
    /// Code from the one-time link the player got in-game.
    pub flow: String,
    pub email: String,
    pub password: String,
}

/// Set the email and password of an account created from the Minecraft
/// server, and log in.
#[utoipa::path(
	context_path = "/vt",
	tag = "vt",
	responses((status = OK, description = "Account claimed and logged in"))
)]
#[post("/claim")]
pub async fn claim_account(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    redis: web::Data<RedisPool>,
    email_queue: web::Data<EmailQueue>,
    body: web::Json<ClaimAccount>,
) -> Result<web::Json<AuthSession>, ApiError> {
    let ClaimAccount {
        flow,
        email,
        password,
    } = body.into_inner();
    let email = email.trim().to_string();

    let user = claimable_account(&flow, &pool, &redis).await?;
    let user_id = user.id;

    ensure_email_is_usable(&redis, &email).await?;
    if !DBUser::get_by_case_insensitive_email(&email, &**pool)
        .await
        .wrap_internal_err("checking if email is taken")?
        .is_empty()
    {
        return Err(ApiError::Request(eyre!(
            "this email is already used by another account"
        )));
    }

    let strength = zxcvbn::zxcvbn(&password, &[&user.username, &email]);
    if strength.score() < Score::Three {
        let hint = strength
            .feedback()
            .and_then(|feedback| feedback.warning())
            .map(|warning| format!(": {warning}"))
            .unwrap_or_default();
        return Err(ApiError::Request(eyre!("password is too weak{hint}")));
    }

    let salt = SaltString::generate(&mut ChaCha20Rng::from_entropy());
    let password_hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .wrap_internal_err("hashing password")?
        .to_string();

    let mut transaction = pool
        .begin()
        .await
        .wrap_internal_err("starting database transaction")?;

    let updated = sqlx::query!(
        "
        UPDATE users
        SET
            email = $2,
            email_verified = FALSE,
            password = $3,
            eligibility_verified_at = NOW()
        WHERE id = $1 AND password IS NULL
        ",
        user_id as DBUserId,
        email,
        password_hash,
    )
    .execute(&mut transaction)
    .await
    .wrap_internal_err("setting account email and password")?;
    if updated.rows_affected() == 0 {
        return Err(ApiError::Request(eyre!(
            "this account is already set up, log in instead"
        )));
    }

    send_verify_email(&email_queue, &mut transaction, &redis, user_id, email)
        .await?;

    let session =
        issue_auth_sessions(req, user_id, &mut transaction, &redis, false)
            .await
            .wrap_auth_err("logging in")?;

    transaction
        .commit()
        .await
        .wrap_internal_err("committing database transaction")?;

    DBFlow::remove(&flow, &redis)
        .await
        .wrap_internal_err("removing account claim link")?;
    DBUser::clear_caches(&[(user_id, Some(user.username))], &redis)
        .await
        .wrap_internal_err("clearing cached account")?;

    Ok(web::Json(session))
}

/// Stands in for a shop's name when the shop can't be found, e.g. if it was deleted.
const UNKNOWN_SHOP: &str = "your shop";

/// Most players the plugin can ask about in one request.
const MAX_NOTIFICATION_PLAYERS: usize = 200;
/// Most unread notifications sent for each player, newest first.
const MAX_GAME_NOTIFICATIONS: usize = 20;
/// How long after an account alert is made that the plugin still receives it.
const ACCOUNT_ALERT_MINUTES: i64 = 10;
/// Email-only notification types, only hinted at in game since they never
/// show on the website.
const ACCOUNT_ALERT_TYPES: &[&str] = &[
    "auth_provider_added",
    "auth_provider_removed",
    "two_factor_enabled",
    "two_factor_removed",
    "password_changed",
    "password_removed",
    "email_changed",
];

/// Online players whose website notifications the plugin wants.
#[derive(Deserialize, utoipa::ToSchema)]
pub struct GameNotificationsRequest {
    /// Minecraft UUIDs of the players.
    #[schema(value_type = Vec<String>)]
    pub uuids: Vec<Uuid>,
}

/// A website notification, written for Minecraft chat.
#[derive(Serialize, utoipa::ToSchema)]
pub struct GameNotification {
    /// ID of the notification, so the plugin pops each one up only once.
    pub id: String,
    /// What happened, in one line.
    pub text: String,
    /// Full website link to open.
    pub link: String,
    /// Whether this is an email-only account alert rather than an unread
    /// website notification.
    pub account_alert: bool,
}

/// A player's unread website notifications and recent account alerts.
#[derive(Serialize, utoipa::ToSchema)]
pub struct PlayerNotifications {
    /// How many website notifications are unread in total.
    pub unread: usize,
    /// The newest unread notifications, then any recent account alerts.
    pub notifications: Vec<GameNotification>,
    /// Full link to the player's notifications page on the website.
    pub link: String,
}

/// Unread website notifications of online players, keyed by Minecraft UUID.
/// Players without a website account are left out.
#[utoipa::path(
	context_path = "/vt",
	tag = "vt",
	responses((status = OK, description = "Notifications for each player with a website account"))
)]
#[post("/notifications", guard = "vt_plugin_key_guard")]
pub async fn game_notifications(
    pool: web::Data<PgPool>,
    redis: web::Data<RedisPool>,
    body: web::Json<GameNotificationsRequest>,
) -> Result<web::Json<HashMap<Uuid, PlayerNotifications>>, ApiError> {
    let uuids = body.into_inner().uuids;
    if uuids.len() > MAX_NOTIFICATION_PLAYERS {
        return Err(ApiError::Request(eyre!("too many players")));
    }

    let accounts = sqlx::query!(
        r#"
        SELECT id, minecraft_uuid AS "minecraft_uuid!"
        FROM users
        WHERE minecraft_uuid = ANY($1)
        "#,
        &uuids,
    )
    .fetch_all(&**pool)
    .await
    .wrap_internal_err("fetching accounts by minecraft uuid")?;

    let user_ids = accounts.iter().map(|a| a.id).collect::<Vec<_>>();
    let alert_types = ACCOUNT_ALERT_TYPES
        .iter()
        .map(|t| t.to_string())
        .collect::<Vec<_>>();
    let alerts = sqlx::query!(
        r#"
        SELECT id, user_id
        FROM notifications
        WHERE user_id = ANY($1)
          AND body ->> 'type' = ANY($2)
          AND created > $3
        "#,
        &user_ids,
        &alert_types,
        Utc::now() - Duration::minutes(ACCOUNT_ALERT_MINUTES),
    )
    .fetch_all(&**pool)
    .await
    .wrap_internal_err("fetching account alerts")?;

    let mut unread_by_account = Vec::new();
    let mut project_ids = Vec::new();
    for account in &accounts {
        let mut unread = DBNotification::get_many_user_exposed_on_site(
            DBUserId(account.id),
            &**pool,
            &redis,
        )
        .await
        .wrap_internal_err("fetching notifications")?
        .into_iter()
        .filter(|n| !n.read)
        .collect::<Vec<_>>();
        unread.sort_by(|a, b| b.created.cmp(&a.created));

        project_ids.extend(
            unread
                .iter()
                .take(MAX_GAME_NOTIFICATIONS)
                .filter_map(|n| notification_project(&n.body)),
        );
        unread_by_account.push(unread);
    }

    let shop_names = DBProject::get_many_ids(&project_ids, &**pool, &redis)
        .await
        .wrap_internal_err("fetching shops")?
        .into_iter()
        .map(|p| (p.inner.id, p.inner.name))
        .collect::<HashMap<_, _>>();

    let mut response = HashMap::new();
    for (account, unread) in accounts.iter().zip(unread_by_account) {
        let mut notifications = unread
            .iter()
            .take(MAX_GAME_NOTIFICATIONS)
            .map(|n| game_notification(n.id.0, &n.body, &shop_names))
            .collect::<Vec<_>>();
        notifications.extend(
            alerts.iter().filter(|a| a.user_id == account.id).map(|a| {
                GameNotification {
                    id: a.id.to_string(),
                    text: "Something changed on your website account. Check your email."
                        .to_string(),
                    link: format!("{}/settings/account", ENV.SITE_URL),
                    account_alert: true,
                }
            }),
        );

        response.insert(
            account.minecraft_uuid,
            PlayerNotifications {
                unread: unread.len(),
                notifications,
                link: format!("{}/dashboard/notifications", ENV.SITE_URL),
            },
        );
    }

    Ok(web::Json(response))
}

/// The shop a notification is about, if any.
fn notification_project(body: &NotificationBody) -> Option<DBProjectId> {
    match body {
        NotificationBody::ProjectUpdate { project_id, .. }
        | NotificationBody::TeamInvite { project_id, .. }
        | NotificationBody::StatusChange { project_id, .. }
        | NotificationBody::ProjectStatusApproved { project_id }
        | NotificationBody::ProjectStatusNeutral { project_id, .. }
        | NotificationBody::ProjectTransferred { project_id, .. } => {
            Some(DBProjectId::from(*project_id))
        }
        NotificationBody::ModeratorMessage { project_id, .. } => {
            project_id.map(DBProjectId::from)
        }
        _ => None,
    }
}

/// A notification in chat-friendly words, using shop names instead of IDs.
fn game_notification(
    id: i64,
    body: &NotificationBody,
    shop_names: &HashMap<DBProjectId, String>,
) -> GameNotification {
    let shop = |project_id: &ProjectId| {
        shop_names
            .get(&DBProjectId::from(*project_id))
            .cloned()
            .unwrap_or_else(|| UNKNOWN_SHOP.to_string())
    };
    let shop_link = |project_id: &ProjectId| format!("/project/{project_id}");

    let (text, link) = match body {
        NotificationBody::StatusChange {
            project_id,
            new_status,
            ..
        }
        | NotificationBody::ProjectStatusNeutral {
            project_id,
            new_status,
            ..
        } => (status_text(&shop(project_id), new_status), shop_link(project_id)),
        NotificationBody::ProjectStatusApproved { project_id } => (
            format!("{} was approved and is now public!", shop(project_id)),
            shop_link(project_id),
        ),
        NotificationBody::ModeratorMessage {
            project_id: Some(project_id),
            ..
        } => (
            format!("Staff sent a message about {}.", shop(project_id)),
            format!("/project/{project_id}/moderation"),
        ),
        NotificationBody::ModeratorMessage {
            report_id: Some(report_id),
            ..
        } => (
            "Staff replied to your report.".to_string(),
            format!("/dashboard/report/{report_id}"),
        ),
        NotificationBody::TeamInvite {
            project_id, role, ..
        } => (
            format!("You were invited to join {} as {role}.", shop(project_id)),
            shop_link(project_id),
        ),
        NotificationBody::ProjectTransferred { project_id, .. } => (
            format!("{} was moved to a new owner.", shop(project_id)),
            shop_link(project_id),
        ),
        NotificationBody::ProjectUpdate { project_id, .. } => (
            format!("{} was updated.", shop(project_id)),
            shop_link(project_id),
        ),
        NotificationBody::OrganizationInvite {
            organization_id, ..
        } => (
            "You were invited to join an organization.".to_string(),
            format!("/organization/{organization_id}"),
        ),
        NotificationBody::LegacyMarkdown { name, link, .. } => {
            (name.clone(), link.clone())
        }
        NotificationBody::Custom { title, .. } => {
            (title.clone(), "/dashboard/notifications".to_string())
        }
        _ => (
            "You have a new website notification.".to_string(),
            "/dashboard/notifications".to_string(),
        ),
    };

    let link = if link.starts_with("http") {
        link
    } else {
        format!("{}{link}", ENV.SITE_URL)
    };

    GameNotification {
        id: id.to_string(),
        text: if text.starts_with(UNKNOWN_SHOP) {
            capitalize_first(&text)
        } else {
            text
        },
        link,
        account_alert: false,
    }
}

/// [text] with its first letter in uppercase, for sentences that start with
/// [`UNKNOWN_SHOP`].
fn capitalize_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// What a shop's new status means, in one line.
fn status_text(shop: &str, status: &ProjectStatus) -> String {
    match status {
        ProjectStatus::Approved => {
            format!("{shop} was approved and is now public!")
        }
        ProjectStatus::Rejected => format!(
            "{shop} needs changes before it can go public. Check staff's message."
        ),
        ProjectStatus::Processing => format!("{shop} was sent for review."),
        status => format!(
            "{shop} is now {}.",
            status.as_friendly_str().to_lowercase()
        ),
    }
}

/// How long after something happens that staff alerts still include it.
const STAFF_ALERT_MINUTES: i64 = 10;
/// Shop statuses whose moderation threads no longer need staff replies.
const SETTLED_SHOP_STATUSES: &[&str] = &["approved", "archived"];

/// Moderation activity for the staff among the online players.
#[derive(Serialize, utoipa::ToSchema)]
pub struct StaffAlerts {
    /// Minecraft UUIDs of the players who are moderators or admins on the website.
    #[schema(value_type = Vec<String>)]
    pub staff: Vec<Uuid>,
    /// Shops waiting in the review queue.
    pub shops_to_review: i64,
    /// Reports that haven't been closed.
    pub open_reports: i64,
    /// Unsettled shops whose newest moderation message is from the owner.
    pub awaiting_reply: i64,
    /// Full link to the review queue on the website.
    pub queue_link: String,
    /// What happened in the last few minutes, oldest first.
    pub events: Vec<StaffEvent>,
}

#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum StaffEventKind {
    /// A shop was submitted for review.
    NewShop,
    /// A shop owner wrote in their shop's moderation thread.
    OwnerReply,
    /// A report was made.
    NewReport,
    /// A reporter wrote in their report's thread.
    ReportReply,
}

/// Something staff should look at.
#[derive(Serialize, utoipa::ToSchema)]
pub struct StaffEvent {
    /// Unique ID, so the plugin pops each one up only once.
    pub id: String,
    pub kind: StaffEventKind,
    /// Name of the shop or player it's about, if any.
    pub name: Option<String>,
    /// Full website link to open.
    pub link: String,
    #[serde(skip)]
    created: chrono::DateTime<Utc>,
}

/// Moderation activity, for the online players who are staff on the website.
/// Returns no events or counts when none of them are staff.
#[utoipa::path(
	context_path = "/vt",
	tag = "vt",
	responses((status = OK, description = "Moderation activity for staff"))
)]
#[post("/staff-alerts", guard = "vt_plugin_key_guard")]
pub async fn staff_alerts(
    pool: web::Data<PgPool>,
    body: web::Json<GameNotificationsRequest>,
) -> Result<web::Json<StaffAlerts>, ApiError> {
    let uuids = body.into_inner().uuids;
    if uuids.len() > MAX_NOTIFICATION_PLAYERS {
        return Err(ApiError::Request(eyre!("too many players")));
    }

    let staff_roles = vec![
        Role::Moderator.as_str().to_string(),
        Role::Admin.as_str().to_string(),
    ];
    let staff = sqlx::query!(
        r#"
        SELECT minecraft_uuid AS "minecraft_uuid!"
        FROM users
        WHERE minecraft_uuid = ANY($1) AND role = ANY($2)
        "#,
        &uuids,
        &staff_roles,
    )
    .fetch_all(&**pool)
    .await
    .wrap_internal_err("fetching staff accounts")?
    .into_iter()
    .map(|row| row.minecraft_uuid)
    .collect::<Vec<_>>();

    let queue_link = format!("{}/moderation", ENV.SITE_URL);
    if staff.is_empty() {
        return Ok(web::Json(StaffAlerts {
            staff,
            shops_to_review: 0,
            open_reports: 0,
            awaiting_reply: 0,
            queue_link,
            events: Vec::new(),
        }));
    }

    let processing = ProjectStatus::Processing.as_str();
    let settled = SETTLED_SHOP_STATUSES
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let counts = sqlx::query!(
        r#"
        SELECT
            (SELECT COUNT(*) FROM mods WHERE status = $1) AS "shops_to_review!",
            (SELECT COUNT(*) FROM reports WHERE NOT closed) AS "open_reports!",
            (
                SELECT COUNT(*)
                FROM (
                    SELECT DISTINCT ON (tm.thread_id) tm.author_id
                    FROM threads_messages tm
                    INNER JOIN threads t ON t.id = tm.thread_id
                    INNER JOIN mods m ON m.id = t.mod_id
                    WHERE tm.body ->> 'type' = 'text'
                      AND m.status <> ALL($3)
                    ORDER BY tm.thread_id, tm.created DESC
                ) latest
                INNER JOIN users u ON u.id = latest.author_id
                WHERE u.role <> ALL($2)
            ) AS "awaiting_reply!"
        "#,
        processing,
        &staff_roles,
        &settled,
    )
    .fetch_one(&**pool)
    .await
    .wrap_internal_err("counting moderation work")?;

    let since = Utc::now() - Duration::minutes(STAFF_ALERT_MINUTES);
    let shop_link = |id: i64| {
        format!("{}/project/{}", ENV.SITE_URL, ProjectId::from(DBProjectId(id)))
    };
    let report_link = |id: i64| {
        format!(
            "{}/moderation/reports/{}",
            ENV.SITE_URL,
            ReportId::from(DBReportId(id))
        )
    };
    let mut events = Vec::new();

    let new_shops = sqlx::query!(
        r#"
        SELECT id, name, queued AS "queued!"
        FROM mods
        WHERE status = $1 AND queued > $2
        "#,
        processing,
        since,
    )
    .fetch_all(&**pool)
    .await
    .wrap_internal_err("fetching newly submitted shops")?;
    events.extend(new_shops.into_iter().map(|shop| StaffEvent {
        id: format!("shop-{}-{}", shop.id, shop.queued.timestamp()),
        kind: StaffEventKind::NewShop,
        name: Some(shop.name),
        link: shop_link(shop.id),
        created: shop.queued,
    }));

    let owner_replies = sqlx::query!(
        r#"
        SELECT tm.id, tm.created, m.id AS shop_id, m.name
        FROM threads_messages tm
        INNER JOIN threads t ON t.id = tm.thread_id
        INNER JOIN mods m ON m.id = t.mod_id
        INNER JOIN users u ON u.id = tm.author_id
        WHERE tm.created > $1
          AND tm.body ->> 'type' = 'text'
          AND u.role <> ALL($2)
        "#,
        since,
        &staff_roles,
    )
    .fetch_all(&**pool)
    .await
    .wrap_internal_err("fetching owner replies")?;
    events.extend(owner_replies.into_iter().map(|reply| StaffEvent {
        id: format!("message-{}", reply.id),
        kind: StaffEventKind::OwnerReply,
        name: Some(reply.name),
        link: format!("{}/moderation", shop_link(reply.shop_id)),
        created: reply.created,
    }));

    let new_reports = sqlx::query!(
        r#"
        SELECT r.id, r.created, COALESCE(m.name, u.username) AS name
        FROM reports r
        LEFT JOIN mods m ON m.id = r.mod_id
        LEFT JOIN users u ON u.id = r.user_id
        WHERE r.created > $1 AND NOT r.closed
        "#,
        since,
    )
    .fetch_all(&**pool)
    .await
    .wrap_internal_err("fetching new reports")?;
    events.extend(new_reports.into_iter().map(|report| StaffEvent {
        id: format!("report-{}", report.id),
        kind: StaffEventKind::NewReport,
        name: report.name,
        link: report_link(report.id),
        created: report.created,
    }));

    let report_replies = sqlx::query!(
        r#"
        SELECT tm.id, tm.created, t.report_id AS "report_id!"
        FROM threads_messages tm
        INNER JOIN threads t ON t.id = tm.thread_id
        INNER JOIN users u ON u.id = tm.author_id
        WHERE tm.created > $1
          AND t.report_id IS NOT NULL
          AND tm.body ->> 'type' = 'text'
          AND u.role <> ALL($2)
        "#,
        since,
        &staff_roles,
    )
    .fetch_all(&**pool)
    .await
    .wrap_internal_err("fetching report replies")?;
    events.extend(report_replies.into_iter().map(|reply| StaffEvent {
        id: format!("message-{}", reply.id),
        kind: StaffEventKind::ReportReply,
        name: None,
        link: report_link(reply.report_id),
        created: reply.created,
    }));

    events.sort_by_key(|event| event.created);

    Ok(web::Json(StaffAlerts {
        staff,
        shops_to_review: counts.shops_to_review,
        open_reports: counts.open_reports,
        awaiting_reply: counts.awaiting_reply,
        queue_link,
        events,
    }))
}
