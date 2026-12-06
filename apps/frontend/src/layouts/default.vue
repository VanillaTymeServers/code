<template>
	<TooltipDirective />

	<div
		ref="main_page"
		class="layout"
		:class="{
			'expanded-mobile-nav': isBrowseMenuOpen,
			'modrinth-parent__no-modal-blurs': !cosmetics.advancedRendering,
		}"
	>
		<div class="pointer-events-none fixed inset-0 z-[-1]">
			<div id="fixed-background-teleport" class="relative"></div>
		</div>
		<div class="pointer-events-none absolute inset-0 z-[-1]">
			<div id="absolute-background-teleport" class="relative"></div>
		</div>
		<div
			class="pride-backdrop pointer-events-none absolute inset-0 z-[-1]"
			:class="{ shown: showPrideBackdrop }"
		></div>
		<SnowFall v-if="festive" />
		<div class="pointer-events-none absolute inset-0 z-50">
			<div
				class="over-the-top-random-animation"
				:style="{ '--_r-count': rCount }"
				:class="{ threshold: rCount > 20, 'rings-expand': rCount >= 40 }"
			>
				<div>
					<div
						class="animation-ring-3 flex items-center justify-center rounded-full border-4 border-solid border-brand bg-brand-highlight opacity-40"
					></div>
					<div
						class="animation-ring-2 flex items-center justify-center rounded-full border-4 border-solid border-brand bg-brand-highlight opacity-60"
					></div>
					<div
						class="animation-ring-1 flex items-center justify-center rounded-full border-4 border-solid border-brand bg-brand-highlight text-9xl font-extrabold text-contrast"
					>
						?
					</div>
				</div>
			</div>
		</div>
		<VerifyEmailBanner
			v-if="
				flags.showAllBanners ||
				(auth.user && !auth.user.email_verified && route.path !== '/auth/verify-email')
			"
			:has-email="!!auth?.user?.email"
		/>
		<PreviewBanner
			v-if="
				flags.showAllBanners || (config.public.buildEnv === 'production' && config.public.preview)
			"
		/>
		<GeneratedStateErrorsBanner
			:errors="generatedStateErrors"
			:api-url="config.public.apiBaseUrl"
		/>

		<header
			class="desktop-only relative z-[5] mx-auto grid max-w-[1280px] grid-cols-[1fr_auto] items-center gap-2 px-6 py-4 lg:grid-cols-[auto_1fr_auto]"
		>
			<div>
				<NuxtLink
					to="/"
					:aria-label="formatMessage(messages.modrinthHomePage)"
					class="group hover:brightness-[--hover-brightness] focus-visible:brightness-[--hover-brightness]"
				>
					<TextLogo
						aria-hidden="true"
						class="h-7 w-auto text-contrast transition-transform group-active:scale-[0.98]"
					/>
				</NuxtLink>
			</div>
			<div class="col-span-2 row-start-2 flex justify-center gap-4 lg:col-span-1 lg:row-start-auto">
				<ButtonLink
					type="quiet"
					to="/discover/shops"
					:class="
						isDiscovering
							? '!bg-[var(--color-button-bg-selected)] !text-[var(--color-button-text-selected)] [&>svg]:!text-[var(--color-button-text-selected)]'
							: isDiscoveringSubpage
								? '!bg-[var(--color-button-bg)] !text-contrast'
								: ''
					"
				>
					<StoreIcon aria-hidden="true" />
					{{ formatMessage(navMenuMessages.shops) }}
				</ButtonLink>
				<TeleportOverflowMenu
					type="quiet"
					:label="formatMessage(navMenuMessages.rulesAndMore)"
					hoverable
					:options="[
						{
							id: 'rules',
							label: formatMessage(navMenuMessages.rules),
							type: 'link',
							to: '/rules',
						},
						{
							id: 'vote',
							label: formatMessage(navMenuMessages.vote),
							type: 'link',
							to: '/vote',
						},
						{
							id: 'competitions',
							label: formatMessage(navMenuMessages.competitions),
							type: 'link',
							to: '/competitions',
						},
						{
							id: 'public-areas',
							label: formatMessage(navMenuMessages.publicAreas),
							type: 'link',
							to: '/public-areas',
						},
						{
							id: 'live-map',
							label: formatMessage(navMenuMessages.liveMap),
							type: 'link',
							href: LIVE_MAP_URL,
							target: '_blank',
						},
						{
							id: 'maps',
							label: formatMessage(navMenuMessages.mapDownloads),
							type: 'link',
							to: '/downloads',
						},
					]"
					:class="[
						'!w-auto !rounded-xl !px-2.5',
						route.name?.startsWith('rules') ||
						route.name === 'vote' ||
						route.name === 'competitions' ||
						route.name === 'downloads' ||
						route.name === 'public-areas'
							? '!bg-[var(--color-button-bg-selected)] !text-[var(--color-button-text-selected)] [&>svg]:!text-[var(--color-button-text-selected)]'
							: '',
					]"
				>
					<CompassIcon aria-hidden="true" />
					<span class="hidden md:contents">{{ formatMessage(navMenuMessages.rulesAndMore) }}</span>
					<span class="contents md:hidden">{{
						formatMessage(navMenuMessages.rulesAndMoreShort)
					}}</span>
					<DropdownIcon aria-hidden="true" class="h-5 w-5" />

					<template #rules>
						<GavelIcon aria-hidden="true" />
						{{ formatMessage(navMenuMessages.rules) }}
					</template>
					<template #vote>
						<VoteIcon aria-hidden="true" />
						{{ formatMessage(navMenuMessages.vote) }}
					</template>
					<template #competitions>
						<CrownIcon aria-hidden="true" />
						{{ formatMessage(navMenuMessages.competitions) }}
					</template>
					<template #public-areas>
						<MapPinIcon aria-hidden="true" />
						{{ formatMessage(navMenuMessages.publicAreas) }}
					</template>
					<template #live-map>
						<EarthSearchIcon aria-hidden="true" />
						{{ formatMessage(navMenuMessages.liveMap) }}
					</template>
					<template #maps>
						<MapArrowDownIcon aria-hidden="true" />
						{{ formatMessage(navMenuMessages.mapDownloads) }}
					</template>
				</TeleportOverflowMenu>
				<ButtonLink
					type="quiet"
					to="/store"
					:class="
						route.name?.startsWith('store')
							? '!bg-[var(--color-button-bg-selected)] !text-[var(--color-button-text-selected)] [&>svg]:!text-[var(--color-button-text-selected)]'
							: ''
					"
				>
					<ShoppingBasketIcon aria-hidden="true" />
					{{ formatMessage(navMenuMessages.store) }}
				</ButtonLink>
			</div>
			<div class="flex items-center gap-1">
				<TeleportOverflowMenu
					v-if="auth.user && isStaff(auth.user)"
					type="quiet"
					:icon-only="false"
					:label="formatMessage(messages.createNew)"
					class="btn-dropdown-animation !gap-1 !rounded-xl !px-2"
					:options="[
						{
							id: 'review-projects',
							label: formatMessage(messages.reviewProjects),
							icon: ScaleIcon,
							type: 'link',
							to: '/moderation',
							tone: 'orange',
						},
						{
							id: 'tech-review',
							label: formatMessage(messages.techReview),
							icon: ShieldAlertIcon,
							type: 'link',
							to: '/moderation/technical-review',
							tone: 'orange',
						},
						{
							id: 'review-reports',
							label: formatMessage(messages.reports),
							icon: ReportIcon,
							type: 'link',
							to: '/moderation/reports',
							tone: 'orange',
						},
						{
							id: 'external-projects',
							label: formatMessage(messages.externalProjects),
							icon: GlobeIcon,
							type: 'link',
							to: '/moderation/external-projects',
							tone: 'orange',
						},
						{
							id: 'global-traces',
							label: 'Global traces',
							icon: HashIcon,
							type: 'link',
							to: '/moderation/global-traces',
							tone: 'orange',
						},
						{
							id: 'delphi-rules',
							label: 'Delphi rules',
							icon: SettingsIcon,
							type: 'link',
							to: '/moderation/technical-review/rules',
							tone: 'orange',
						},
						{ type: 'divider' },
						{
							id: 'file-lookup',
							label: 'File lookup',
							icon: FileSearchCornerIcon,
							type: 'link',
							to: '/admin/file_lookup',
						},
						{
							id: 'user-lookup',
							label: 'User lookup',
							icon: UserSearchIcon,
							type: 'link',
							to: '/admin/user_lookup',
							shown: isAdmin(auth.user),
						},
						{
							type: 'divider',
							shown: isAdmin(auth.user),
						},
						{
							id: 'analytics-events',
							label: 'Analytics events',
							icon: ChartIcon,
							type: 'link',
							to: '/admin/analytics/events',
							shown: isAdmin(auth.user),
						},
						{ type: 'divider' },
						{
							id: 'email-templates',
							label: 'Email templates',
							icon: MailIcon,
							type: 'link',
							to: '/admin/emails',
						},
						{
							id: 'document-templates',
							label: 'Document templates',
							icon: BookOpenIcon,
							type: 'link',
							to: '/admin/docs',
						},
					]"
				>
					<ShieldUserIcon aria-hidden="true" />
					<DropdownIcon aria-hidden="true" class="h-5 w-5 text-secondary" />
				</TeleportOverflowMenu>
				<TeleportOverflowMenu
					v-if="auth.user"
					type="quiet"
					:icon-only="false"
					:label="formatMessage(messages.createNew)"
					class="btn-dropdown-animation !gap-1 !rounded-xl !px-2"
					:options="[
						{
							id: 'new-project',
							label: formatMessage(messages.newProject),
							icon: BoxPlusIcon,
							action: (event) => requireVerifiedEmail(() => $refs.modal_creation.show(event)),
						},
						{
							id: 'new-collection',
							label: formatMessage(messages.newCollection),
							icon: CollectionPlusIcon,
							action: (event) =>
								requireVerifiedEmail(() => $refs.modal_collection_creation.show(event)),
						},
						{ type: 'divider' },
						{
							id: 'new-organization',
							label: formatMessage(messages.newOrganization),
							icon: OrganizationPlusIcon,
							action: (event) =>
								requireVerifiedEmail(() => $refs.modal_organization_creation.show(event)),
						},
					]"
				>
					<PlusIcon aria-hidden="true" />
					{{ formatMessage(messages.publish) }}
				</TeleportOverflowMenu>
				<TeleportOverflowMenu
					v-if="auth.user"
					type="quiet"
					size="lg"
					interaction="none"
					:icon-only="false"
					:label="formatMessage(commonMessages.moreOptionsButton)"
					class="btn-dropdown-animation !gap-1 !rounded-xl !px-2 !pr-1"
					:options="userMenuOptions"
				>
					<Avatar :src="auth.user.avatar_url" aria-hidden="true" circle />
					<DropdownIcon class="h-5 w-5 text-secondary" />
					<template
						v-for="account in accountSwitcherAccounts"
						:key="account.id"
						#[account.optionId]
					>
						<Avatar :src="account.avatarUrl" size="1.25rem" aria-hidden="true" circle />
						{{ account.username }}
						<UserRoleIcon :role="account.role" />
					</template>
				</TeleportOverflowMenu>
				<template v-else>
					<TeleportOverflowMenu
						v-if="accountSwitcherAccounts.length > 0"
						type="colored"
						color="brand"
						:icon-only="false"
						:label="formatMessage(commonMessages.signInButton)"
						class="btn-dropdown-animation !gap-1 !pr-1"
						:options="accountSwitcherOptions"
					>
						<LogInIcon aria-hidden="true" />
						{{ formatMessage(commonMessages.signInButton) }}
						<DropdownIcon class="h-5 w-5" />
						<template
							v-for="account in accountSwitcherAccounts"
							:key="account.id"
							#[account.optionId]
						>
							<Avatar :src="account.avatarUrl" size="1.25rem" aria-hidden="true" circle />
							{{ account.username }}
							<UserRoleIcon :role="account.role" />
						</template>
					</TeleportOverflowMenu>
					<ButtonLink v-else type="colored" color="brand" :to="signInRouteObj">
						<LogInIcon aria-hidden="true" />
						{{ formatMessage(commonMessages.signInButton) }}
					</ButtonLink>
					<ButtonLink
						v-tooltip="formatMessage(commonMessages.settingsLabel)"
						to="/settings"
						class="!w-9 !rounded-full !px-0"
					>
						<SettingsIcon :aria-label="formatMessage(commonMessages.settingsLabel)" />
					</ButtonLink>
				</template>
			</div>
		</header>
		<header class="mobile-navigation mobile-only">
			<div
				class="nav-menu nav-menu-browse"
				:class="{ expanded: isBrowseMenuOpen }"
				@focusin="isBrowseMenuOpen = true"
				@focusout="isBrowseMenuOpen = false"
			>
				<div class="links cascade-links">
					<ButtonLink
						v-for="navRoute in navRoutes"
						:key="navRoute.href"
						v-bind="
							navRoute.external ? { href: navRoute.href, target: '_blank' } : { to: navRoute.href }
						"
						class="!h-auto !whitespace-normal"
					>
						{{ navRoute.label }}
					</ButtonLink>
				</div>
			</div>
			<div
				class="nav-menu nav-menu-mobile"
				:class="{ expanded: isMobileMenuOpen }"
				@focusin="isMobileMenuOpen = true"
				@focusout="isMobileMenuOpen = false"
			>
				<div class="account-container">
					<ButtonLink
						v-if="auth.user"
						:to="`/user/${auth.user.username}`"
						class="account-button !h-auto !whitespace-normal"
					>
						<Avatar
							:src="auth.user.avatar_url"
							class="user-icon"
							:alt="formatMessage(messages.yourAvatarAlt)"
							aria-hidden="true"
							circle
						/>
						<div class="account-text">
							<div>@{{ auth.user.username }}</div>
							<div>{{ formatMessage(commonMessages.visitYourProfile) }}</div>
						</div>
					</ButtonLink>
					<ButtonLink
						v-else
						type="colored"
						color="brand"
						:to="signInRouteObj"
						class="!h-auto !whitespace-normal"
					>
						<LogInIcon aria-hidden="true" /> {{ formatMessage(commonMessages.signInButton) }}
					</ButtonLink>
				</div>
				<div class="links">
					<template v-if="auth.user">
						<Button
							type="colored"
							color="red"
							class="!h-auto !whitespace-normal"
							@click="logoutUser()"
						>
							<LogOutIcon aria-hidden="true" />
							{{ formatMessage(commonMessages.signOutButton) }}
						</Button>
						<Button class="!h-auto !whitespace-normal" @click="$refs.modal_creation.show()">
							<PlusIcon aria-hidden="true" />
							{{ formatMessage(commonMessages.createAProjectButton) }}
						</Button>
						<ButtonLink class="!h-auto !whitespace-normal" to="/dashboard/collections">
							<LibraryIcon class="icon" />
							{{ formatMessage(commonMessages.collectionsLabel) }}
						</ButtonLink>
						<ButtonLink
							v-if="auth.user.role === 'moderator' || auth.user.role === 'admin'"
							class="!h-auto !whitespace-normal"
							to="/moderation"
						>
							<ScaleIcon aria-hidden="true" />
							{{ formatMessage(commonMessages.moderationLabel) }}
						</ButtonLink>
						<ButtonLink
							v-if="flags.developerMode"
							class="!h-auto !whitespace-normal"
							to="/settings/flags"
						>
							<ToggleRightIcon aria-hidden="true" />
							{{ formatMessage(commonSettingsMessages.featureFlags) }}
						</ButtonLink>
					</template>
					<ButtonLink class="!h-auto !whitespace-normal" to="/settings">
						<SettingsIcon aria-hidden="true" />
						{{ formatMessage(commonMessages.settingsLabel) }}
					</ButtonLink>
					<Button class="!h-auto !whitespace-normal" @click="changeTheme">
						<MoonIcon v-if="$theme.active === 'light'" class="icon" />
						<SunIcon v-else class="icon" />
						<span class="dropdown-item__text">
							{{ formatMessage(messages.changeTheme) }}
						</span>
					</Button>
				</div>
			</div>
			<div class="mobile-navbar" :class="{ expanded: isBrowseMenuOpen || isMobileMenuOpen }">
				<ButtonLink
					to="/"
					type="quiet"
					interaction="none"
					class="tab !h-auto !rounded-none !px-0"
					:title="formatMessage(navMenuMessages.home)"
					:aria-label="formatMessage(navMenuMessages.home)"
				>
					<HomeIcon aria-hidden="true" />
				</ButtonLink>
				<Button
					type="quiet"
					interaction="none"
					class="tab !h-auto !rounded-none !px-0"
					:class="{ 'router-link-exact-active': isBrowseMenuOpen }"
					:title="formatMessage(navMenuMessages.discover)"
					:aria-label="formatMessage(navMenuMessages.discover)"
					@click="toggleBrowseMenu()"
				>
					<template v-if="auth.user">
						<CompassIcon aria-hidden="true" />
					</template>
					<template v-else>
						<CompassIcon aria-hidden="true" class="smaller" />
						{{ formatMessage(navMenuMessages.discover) }}
					</template>
				</Button>
				<template v-if="auth.user">
					<ButtonLink
						to="/dashboard/notifications"
						type="quiet"
						interaction="none"
						class="tab !h-auto !rounded-none !px-0"
						:aria-label="formatMessage(commonMessages.notificationsLabel)"
						:class="{
							'no-active': isMobileMenuOpen || isBrowseMenuOpen,
						}"
						:title="formatMessage(commonMessages.notificationsLabel)"
						@click="
							() => {
								isMobileMenuOpen = false
								isBrowseMenuOpen = false
							}
						"
					>
						<BellIcon aria-hidden="true" />
					</ButtonLink>
					<ButtonLink
						to="/dashboard"
						type="quiet"
						interaction="none"
						class="tab !h-auto !rounded-none !px-0"
						:aria-label="formatMessage(commonMessages.dashboardLabel)"
						:title="formatMessage(commonMessages.dashboardLabel)"
					>
						<ChartIcon aria-hidden="true" />
					</ButtonLink>
				</template>
				<Button
					type="quiet"
					interaction="none"
					class="tab !h-auto !rounded-none !px-0"
					:title="formatMessage(messages.toggleMenu)"
					:aria-label="
						isMobileMenuOpen ? formatMessage(messages.closeMenu) : formatMessage(messages.openMenu)
					"
					@click="toggleMobileMenu()"
				>
					<template v-if="!auth.user">
						<HamburgerIcon v-if="!isMobileMenuOpen" aria-hidden="true" />
						<XIcon v-else aria-hidden="true" />
					</template>
					<template v-else>
						<Avatar
							:src="auth.user.avatar_url"
							class="user-icon"
							:class="{ expanded: isMobileMenuOpen }"
							:alt="formatMessage(messages.yourAvatarAlt)"
							aria-hidden="true"
							circle
						/>
					</template>
				</Button>
			</div>
		</header>
		<main class="min-h-[calc(100vh-4.5rem-310.59px)]">
			<ProjectCreateModal v-if="auth.user" ref="modal_creation" />
			<CollectionCreateModal ref="modal_collection_creation" />
			<OrganizationCreateModal ref="modal_organization_creation" />
			<slot id="main" />
		</main>
		<ModrinthFooter />
	</div>
</template>
<script setup>
import {
	ArrowLeftRightIcon,
	BellIcon,
	BookOpenIcon,
	BoxIcon,
	BoxPlusIcon,
	ChartIcon,
	CollectionPlusIcon,
	CompassIcon,
	CrownIcon,
	DropdownIcon,
	EarthSearchIcon,
	FileSearchCornerIcon,
	GavelIcon,
	GlobeIcon,
	HamburgerIcon,
	HashIcon,
	HomeIcon,
	LibraryIcon,
	LogInIcon,
	LogOutIcon,
	MailIcon,
	MapArrowDownIcon,
	MapPinIcon,
	MoonIcon,
	OrganizationIcon,
	OrganizationPlusIcon,
	PlusIcon,
	ReportIcon,
	ScaleIcon,
	SettingsIcon,
	ShieldAlertIcon,
	ShieldUserIcon,
	ShoppingBasketIcon,
	StoreIcon,
	SunIcon,
	ToggleRightIcon,
	UserIcon,
	UserSearchIcon,
	VoteIcon,
	XIcon,
} from '@modrinth/assets'
import {
	Avatar,
	Button,
	ButtonLink,
	commonMessages,
	commonSettingsMessages,
	defineMessages,
	injectModrinthClient,
	injectNotificationManager,
	injectUserPreferences,
	TeleportOverflowMenu,
	TooltipDirective,
	UserRoleIcon,
	useVIntl,
} from '@modrinth/ui'
import { isAdmin, isStaff } from '@modrinth/utils'

import TextLogo from '~/components/brand/TextLogo.vue'
import GeneratedStateErrorsBanner from '~/components/ui/banner/GeneratedStateErrorsBanner.vue'
import PreviewBanner from '~/components/ui/banner/PreviewBanner.vue'
import VerifyEmailBanner from '~/components/ui/banner/VerifyEmailBanner.vue'
import CollectionCreateModal from '~/components/ui/create/CollectionCreateModal.vue'
import OrganizationCreateModal from '~/components/ui/create/OrganizationCreateModal.vue'
import ProjectCreateModal from '~/components/ui/create/ProjectCreateModal.vue'
import ModrinthFooter from '~/components/ui/ModrinthFooter.vue'
import SnowFall from '~/components/ui/SnowFall.vue'
import {
	forgetStoredAccount,
	switchToSignedOut,
	switchToStoredAccount,
	useStoredAccounts,
} from '~/composables/accounts.ts'
import { getSignInRouteObj } from '~/composables/auth.ts'
import { useFestive } from '~/composables/festive'
import { fetchCurrentSeasonShops } from '~/composables/queries/season'
import { logout } from '~/composables/user.js'
import { errors as generatedStateErrors } from '~/generated/state.json'
import { LIVE_MAP_URL } from '~/helpers/homepage'
import { provideCurrentProjectId } from '~/providers/current-project.ts'

const PRIDE_MONTH = 5
const showPrideBackdrop = computed(() => new Date().getMonth() === PRIDE_MONTH)

const { enabled: festive } = useFestive()
useHead({ htmlAttrs: { class: () => (festive.value ? ['festive'] : []) } })

const { formatMessage } = useVIntl()
const { addNotification } = injectNotificationManager()
const { updatePreferences } = injectUserPreferences()

const auth = await useAuth()

const cosmetics = useCosmetics()
const flags = useFeatureFlags()

const config = useRuntimeConfig()
const route = useNativeRoute()
const router = useNativeRouter()
const signInRouteObj = computed(() => getSignInRouteObj(route))
const storedAccounts = useStoredAccounts()
const link = config.public.siteUrl + route.path.replace(/\/+$/, '')
const client = injectModrinthClient()

const currentProjectId = ref()
provideCurrentProjectId(currentProjectId)

function requireVerifiedEmail(action) {
	if (!auth.value.user?.email_verified) {
		addNotification({
			title: formatMessage(messages.emailVerificationRequired),
			text: formatMessage(messages.verifyEmailBeforePublishing),
			type: 'error',
		})
		return
	}

	action()
}

const navMenuMessages = defineMessages({
	home: {
		id: 'layout.nav.home',
		defaultMessage: 'Home',
	},
	discover: {
		id: 'layout.nav.discover',
		defaultMessage: 'Discover',
	},
	shops: {
		id: 'layout.nav.shops',
		defaultMessage: 'Shops',
	},
	rulesAndMore: {
		id: 'layout.nav.rules-and-more',
		defaultMessage: 'Rules & more',
	},
	rulesAndMoreShort: {
		id: 'layout.nav.rules-and-more-short',
		defaultMessage: 'Rules +',
	},
	rules: {
		id: 'layout.nav.rules',
		defaultMessage: 'Rules',
	},
	vote: {
		id: 'layout.nav.vote',
		defaultMessage: 'Vote',
	},
	competitions: {
		id: 'layout.nav.competitions',
		defaultMessage: 'Competitions',
	},
	publicAreas: {
		id: 'layout.nav.public-areas',
		defaultMessage: 'Public areas',
	},
	liveMap: {
		id: 'layout.nav.live-map',
		defaultMessage: 'Live map',
	},
	mapDownloads: {
		id: 'layout.nav.map-downloads',
		defaultMessage: 'Map downloads',
	},
	store: {
		id: 'layout.nav.store',
		defaultMessage: 'Store',
	},
})

const messages = defineMessages({
	toggleMenu: {
		id: 'layout.menu-toggle.action',
		defaultMessage: 'Toggle menu',
	},
	yourAvatarAlt: {
		id: 'layout.avatar.alt',
		defaultMessage: 'Your avatar',
	},
	changeTheme: {
		id: 'layout.action.change-theme',
		defaultMessage: 'Change theme',
	},
	modrinthHomePage: {
		id: 'layout.nav.modrinth-home-page',
		defaultMessage: 'Vanilla Tyme home page',
	},
	createNew: {
		id: 'layout.action.create-new',
		defaultMessage: 'Create new...',
	},
	publish: {
		id: 'layout.action.publish',
		defaultMessage: 'Publish',
	},
	emailVerificationRequired: {
		id: 'layout.publish.email-verification-required.title',
		defaultMessage: 'Email verification required',
	},
	verifyEmailBeforePublishing: {
		id: 'layout.publish.email-verification-required.description',
		defaultMessage: 'You must verify your email before publishing on Vanilla Tyme.',
	},
	reviewProjects: {
		id: 'layout.action.review-projects',
		defaultMessage: 'Project review',
	},
	techReview: {
		id: 'layout.action.tech-review',
		defaultMessage: 'Tech review',
	},
	reports: {
		id: 'layout.action.reports',
		defaultMessage: 'Review reports',
	},
	externalProjects: {
		id: 'layout.action.external-projects',
		defaultMessage: 'External projects',
	},
	userLookup: {
		id: 'layout.action.user-lookup',
		defaultMessage: 'User lookup',
	},
	fileLookup: {
		id: 'layout.action.file-lookup',
		defaultMessage: 'File lookup',
	},
	manageServerNotices: {
		id: 'layout.action.manage-server-notices',
		defaultMessage: 'Manage server notices',
	},
	analyticsEvents: {
		id: 'layout.action.analytics-events',
		defaultMessage: 'Analytics events',
	},
	newProject: {
		id: 'layout.action.new-shop',
		defaultMessage: 'New shop',
	},
	newCollection: {
		id: 'layout.action.new-collection',
		defaultMessage: 'New collection',
	},
	newOrganization: {
		id: 'layout.action.new-organization',
		defaultMessage: 'New organization',
	},
	profile: {
		id: 'layout.nav.profile',
		defaultMessage: 'Profile',
	},
	savedProjects: {
		id: 'layout.nav.saved-projects',
		defaultMessage: 'Saved projects',
	},
	projects: {
		id: 'layout.nav.projects',
		defaultMessage: 'My shops',
	},
	organizations: {
		id: 'layout.nav.organizations',
		defaultMessage: 'Organizations',
	},
	revenue: {
		id: 'layout.nav.revenue',
		defaultMessage: 'Revenue',
	},
	activeReports: {
		id: 'layout.nav.active-reports',
		defaultMessage: 'Active reports',
	},
	switchAccount: {
		id: 'layout.nav.switch-account',
		defaultMessage: 'Switch account',
	},
	addAccount: {
		id: 'layout.nav.add-account',
		defaultMessage: 'Add account',
	},
	removeAccount: {
		id: 'layout.nav.remove-account',
		defaultMessage: 'Remove account',
	},
	accountSwitchFailed: {
		id: 'layout.nav.switch-account-failed',
		defaultMessage: "Couldn't switch accounts. Please try again.",
	},
	openMenu: {
		id: 'layout.mobile.open-menu',
		defaultMessage: 'Open menu',
	},
	closeMenu: {
		id: 'layout.mobile.close-menu',
		defaultMessage: 'Close menu',
	},
})

useFavicon()
useHead({
	link: [
		{
			rel: 'canonical',
			href: link,
		},
	],
})
useSeoMeta({
	title: 'Vanilla Tyme SMP',
	description: () =>
		formatMessage({
			id: 'layout.meta.description',
			defaultMessage:
				'Vanilla Tyme SMP is a Minecraft server that is focused on providing a vanilla experience with a few quality of life plugins.',
		}),
	publisher: 'Vanilla Tyme SMP',
	themeColor: '#5b8cff',
	colorScheme: 'dark light',

	// OpenGraph
	ogTitle: 'Vanilla Tyme',
	ogSiteName: 'Vanilla Tyme SMP',
	ogDescription: () =>
		formatMessage({
			id: 'layout.meta.og-description',
			defaultMessage:
				'Vanilla Tyme SMP is a Minecraft server that is focused on providing a vanilla experience with a few quality of life plugins.',
		}),
	ogType: 'website',
	ogImage: 'https://cdn.vanillatyme.com/placeholders/scoop.png',
	ogUrl: link,

	// Twitter
	twitterCard: 'summary',
	twitterSite: '@VanillaTyme',
})

const isMobileMenuOpen = ref(false)
const isBrowseMenuOpen = ref(false)
const navRoutes = computed(() => [
	{
		id: 'shops',
		label: formatMessage(navMenuMessages.shops),
		href: '/discover/shops',
	},
	{
		label: formatMessage(navMenuMessages.rules),
		href: '/rules',
	},
	{
		label: formatMessage(navMenuMessages.vote),
		href: '/vote',
	},
	{
		label: formatMessage(navMenuMessages.competitions),
		href: '/competitions',
	},
	{
		label: formatMessage(navMenuMessages.publicAreas),
		href: '/public-areas',
	},
	{
		label: formatMessage(navMenuMessages.liveMap),
		href: LIVE_MAP_URL,
		external: true,
	},
	{
		label: formatMessage(navMenuMessages.mapDownloads),
		href: '/downloads',
	},
	{
		label: formatMessage(navMenuMessages.store),
		href: '/store',
	},
])

const accountSwitcherAccounts = computed(() =>
	storedAccounts.value.map((account) => ({
		...account,
		optionId: `account-${account.id}`,
		current: account.id === auth.value.user?.id,
	})),
)

const accountSwitcherOptions = computed(() => [
	...accountSwitcherAccounts.value.map((account) => ({
		id: account.optionId,
		label: account.username,
		selected: account.current,
		action: () => switchAccount(account),
		trailingAction: {
			label: formatMessage(messages.removeAccount),
			icon: XIcon,
			color: 'red',
			action: () => removeAccount(account),
		},
	})),
	{
		type: 'divider',
	},
	{
		id: 'add-account',
		label: formatMessage(messages.addAccount),
		icon: PlusIcon,
		type: 'link',
		to: signInRouteObj.value,
	},
])

async function switchAccount(account) {
	if (account.current) return

	const result = await switchToStoredAccount(account)
	if (result === 'error') {
		addNotification({
			title: formatMessage(commonMessages.errorNotificationTitle),
			text: formatMessage(messages.accountSwitchFailed),
			type: 'error',
		})
	}
}

async function removeAccount(account) {
	if (account.current) {
		await logout()
		return
	}

	forgetStoredAccount(account.id)
}

const userMenuOptions = computed(() => {
	const user = auth.value.user
	if (!user) return []

	let options = [
		{
			id: 'profile',
			label: formatMessage(messages.profile),
			icon: UserIcon,
			type: 'link',
			to: `/user/${user.username}`,
		},
		{
			id: 'flags',
			label: formatMessage(commonSettingsMessages.featureFlags),
			icon: ToggleRightIcon,
			type: 'link',
			to: '/settings/flags',
			shown: flags.value.developerMode,
		},
		{
			id: 'settings',
			label: formatMessage(commonMessages.settingsLabel),
			icon: SettingsIcon,
			type: 'link',
			to: '/settings',
		},
	]

	// TODO: Only show if user has projects
	options = [
		...options,
		{
			type: 'divider',
		},
		{
			id: 'notifications',
			label: formatMessage(commonMessages.notificationsLabel),
			icon: BellIcon,
			type: 'link',
			to: '/dashboard/notifications',
		},
		{
			id: 'reports',
			label: formatMessage(messages.activeReports),
			icon: ReportIcon,
			type: 'link',
			to: '/dashboard/reports',
		},
		{
			id: 'saved',
			label: formatMessage(commonMessages.collectionsLabel),
			icon: LibraryIcon,
			type: 'link',
			to: '/dashboard/collections',
		},
		{
			type: 'divider',
		},
		{
			id: 'projects',
			label: formatMessage(messages.projects),
			icon: BoxIcon,
			type: 'link',
			to: '/dashboard/projects',
		},
		{
			id: 'organizations',
			label: formatMessage(messages.organizations),
			icon: OrganizationIcon,
			type: 'link',
			to: '/dashboard/organizations',
		},
		{
			id: 'analytics',
			label: formatMessage(commonMessages.analyticsButton),
			icon: ChartIcon,
			type: 'link',
			to: '/dashboard/analytics',
		},
	]

	options = [
		...options,
		{
			type: 'divider',
		},
		{
			id: 'switch-account',
			label: formatMessage(messages.switchAccount),
			icon: ArrowLeftRightIcon,
			type: 'submenu',
			options: accountSwitcherOptions.value,
		},
		{
			id: 'sign-out',
			label: formatMessage(commonMessages.signOutButton),
			icon: LogOutIcon,
			tone: 'red',
			hoverFilled: true,
			action: () => logoutUser(),
		},
	]
	return options
})

const isDiscovering = computed(
	() => route.name && route.name.startsWith('discover-') && !route.query.sid,
)

const isDiscoveringSubpage = computed(
	() => route.name && route.name.startsWith('type-project') && !route.query.sid,
)

const rCount = ref(0)

const disableRandomProjects = ref(false)

const disableRandomProjectsForRoute = computed(
	() =>
		route.name.startsWith('hosting') ||
		route.name.includes('settings') ||
		route.name.includes('admin'),
)

async function onKeyDown(event) {
	if (disableRandomProjects.value || disableRandomProjectsForRoute.value) {
		return
	}

	if (event.key === 'r') {
		rCount.value++
	}

	if (rCount.value >= 40) {
		rCount.value = 0
		await goToRandomShop()
	}
}

async function goToRandomShop() {
	const shops = await fetchCurrentSeasonShops(client, { limit: 100 }).catch((err) => {
		console.error(err)
		return []
	})
	if (shops.length === 0) return

	const shop = shops[Math.floor(Math.random() * shops.length)]
	await router.push(`/shop/${shop.slug ?? shop.project_id}`)
}

function onKeyUp(event) {
	if (event.key === 'r') {
		rCount.value = 0
	}
}

onMounted(() => {
	if (window && import.meta.client) {
		window.history.scrollRestoration = 'auto'
	}

	runAnalytics()

	window.addEventListener('keydown', onKeyDown)
	window.addEventListener('keyup', onKeyUp)
})

watch(
	() => route.path,
	() => {
		isMobileMenuOpen.value = false
		isBrowseMenuOpen.value = false

		if (import.meta.client) {
			document.body.style.overflowY = 'scroll'
			document.body.setAttribute('tabindex', '-1')
			document.body.removeAttribute('tabindex')
		}

		runAnalytics()
	},
)

async function logoutUser() {
	await switchToSignedOut(client)
}

function runAnalytics() {
	if (import.meta.dev) {
		return
	}

	const config = useRuntimeConfig()
	const replacedUrl = config.public.apiBaseUrl.replace('v2/', '')

	try {
		setTimeout(() => {
			$fetch(`${replacedUrl}analytics/view`, {
				method: 'POST',
				body: {
					url: window.location.href,
				},
				headers: {
					Authorization: auth.value.token,
				},
			})
				.then(() => {})
				.catch(() => {})
		})
	} catch (e) {
		console.error(`Sending analytics failed (CORS error? If so, ignore)`, e)
	}
}
function toggleMobileMenu() {
	isMobileMenuOpen.value = !isMobileMenuOpen.value
	if (isMobileMenuOpen.value) {
		isBrowseMenuOpen.value = false
	}
}
function toggleBrowseMenu() {
	isBrowseMenuOpen.value = !isBrowseMenuOpen.value

	if (isBrowseMenuOpen.value) {
		isMobileMenuOpen.value = false
	}
}

const theme = useTheme()

function changeTheme() {
	const selectedTheme = theme.cycle()
	if (!theme.syncAcrossDevices) return

	void updatePreferences({
		appearance: {
			auto: false,
			theme: selectedTheme,
		},
	}).catch(() => undefined)
}
</script>

<style lang="scss">
@import '~/assets/styles/global.scss';
// @import '@modrinth/assets';

.layout {
	min-height: 100vh;
	display: block;

	@media screen and (min-width: 1024px) {
		min-height: calc(100vh - var(--spacing-card-bg));
	}

	main {
		grid-area: main;
	}
}

@media (min-width: 1024px) {
	.layout {
		main {
			.alpha-alert {
				margin: 1rem;

				.wrapper {
					padding: 1rem 2rem 1rem 1rem;
				}
			}
		}
	}
}

@media (max-width: 1200px) {
	.app-btn {
		display: none;
	}
}

.mobile-navigation {
	display: none;

	.nav-menu {
		width: 100%;
		position: fixed;
		bottom: calc(var(--size-mobile-navbar-height) - var(--size-rounded-card));
		padding-bottom: var(--size-rounded-card);
		left: 0;
		background-color: var(--color-raised-bg);
		z-index: 11; // 20 = modals, 10 = svg icons
		transform: translateY(calc(100% + env(safe-area-inset-bottom)));
		transition: transform 0.4s cubic-bezier(0.54, 0.84, 0.42, 1);
		border-radius: var(--size-rounded-card) var(--size-rounded-card) 0 0;
		box-shadow: 0 0 20px 2px rgba(0, 0, 0, 0);

		.links,
		.account-container {
			display: grid;
			grid-template-columns: repeat(1, 1fr);
			grid-gap: 1rem;
			justify-content: center;
			padding: 1rem;

			> button,
			> a {
				width: 100%;
				max-width: 500px;
				padding: 0.75rem;
				justify-content: center;
				font-weight: 600;
				font-size: 1rem;
				margin: 0 auto;
			}
		}

		.cascade-links {
			@media screen and (min-width: 354px) {
				grid-template-columns: repeat(2, 1fr);
			}

			@media screen and (min-width: 674px) {
				grid-template-columns: repeat(3, 1fr);
			}
		}

		&-browse {
			&.expanded {
				transform: translateY(0);
				box-shadow: 0 0 20px 2px rgba(0, 0, 0, 0.3);
			}
		}

		&-mobile {
			.account-container {
				opacity: 0;
				padding-bottom: 0;
				pointer-events: none;
				transition: opacity 0.15s ease-in-out;
				visibility: hidden;

				.account-button {
					padding: var(--spacing-card-md);
					display: flex;
					align-items: center;
					justify-content: center;
					gap: 0.5rem;

					.user-icon {
						width: 2.25rem;
						height: 2.25rem;
					}

					.account-text {
						flex-grow: 0;
					}
				}
			}

			&.expanded {
				transform: translateY(0);
				box-shadow: 0 0 20px 2px rgba(0, 0, 0, 0.3);

				.account-container {
					opacity: 1;
					pointer-events: auto;
					visibility: visible;
				}
			}
		}
	}

	.mobile-navbar {
		display: flex;
		height: calc(var(--size-mobile-navbar-height) + env(safe-area-inset-bottom));
		border-radius: var(--size-rounded-card) var(--size-rounded-card) 0 0;
		padding-bottom: env(safe-area-inset-bottom);
		position: fixed;
		left: 0;
		bottom: 0;
		background-color: var(--color-raised-bg);
		box-shadow: 0 0 20px 2px rgba(0, 0, 0, 0.3);
		z-index: 11; // 20 = modals, 10 = svg icons
		width: 100%;
		align-items: center;
		justify-content: space-between;
		transition: border-radius 0.3s ease-out;
		border-top: 2px solid rgba(0, 0, 0, 0);
		box-sizing: border-box;

		&::after {
			content: '';
			position: absolute;
			bottom: 2px;
			left: 0;
			width: 100%;
			height: 300px;
			background-color: var(--color-raised-bg);
			transform: translateY(100%);
		}

		&.expanded {
			box-shadow: none;
			border-radius: 0;
		}

		.tab {
			position: relative;
			background: none;
			display: flex;
			flex-basis: 0;
			justify-content: center;
			align-items: center;
			flex-direction: row;
			gap: 0.25rem;
			font-weight: bold;
			padding: 0;
			transition: color ease-in-out 0.15s;
			color: var(--color-text-inactive);
			text-align: center;

			&.browse {
				svg {
					transform: rotate(180deg);
					transition: transform ease-in-out 0.3s;

					&.closed {
						transform: rotate(0deg);
					}
				}
			}

			&.bubble {
				&::after {
					background-color: var(--color-brand);
					border-radius: var(--size-rounded-max);
					content: '';
					height: 0.5rem;
					position: absolute;
					left: 1.5rem;
					top: 0;
					width: 0.5rem;
				}
			}

			svg {
				height: 1.75rem;
				width: 1.75rem;

				&.smaller {
					width: 1.25rem;
					height: 1.25rem;
				}
			}

			.user-icon {
				width: 2rem;
				height: 2rem;
				transition: border ease-in-out 0.15s;
				border: 0 solid var(--color-brand);
				box-sizing: border-box;

				&.expanded {
					border: 2px solid var(--color-brand);
				}
			}

			&:hover,
			&:focus {
				color: var(--color-text);
			}

			&:first-child {
				margin-left: 2rem;
			}

			&:last-child {
				margin-right: 2rem;
			}

			&.router-link-exact-active:not(&.no-active) {
				svg {
					color: var(--color-brand);
				}

				color: var(--color-brand);
			}
		}
	}
}

@media (pointer: coarse) and (max-width: 640px) {
	.desktop-only {
		display: none;
	}
}

@media (pointer: coarse) and (max-width: 640px) {
	.mobile-navigation {
		display: flex;
	}
}

.over-the-top-random-animation {
	position: fixed;
	z-index: 100;
	inset: 0;
	display: flex;
	justify-content: center;
	align-items: center;
	pointer-events: none;
	scale: 0.5;
	transition: all 0.5s ease-out;
	opacity: 0;
	animation:
		tilt-shaking calc(0.2s / (max((var(--_r-count) - 20), 1) / 20)) linear infinite,
		translate-x-shaking calc(0.3s / (max((var(--_r-count) - 20), 1) / 20)) linear infinite,
		translate-y-shaking calc(0.25s / (max((var(--_r-count) - 20), 1) / 20)) linear infinite;

	&.threshold {
		opacity: 1;
	}

	&.rings-expand {
		scale: 0.8;
		opacity: 0;

		.animation-ring-1 {
			width: 25rem;
			height: 25rem;
		}

		.animation-ring-2 {
			width: 50rem;
			height: 50rem;
		}

		.animation-ring-3 {
			width: 100rem;
			height: 100rem;
		}
	}

	> div {
		position: relative;
		display: flex;
		justify-content: center;
		align-items: center;
		width: fit-content;
		height: fit-content;

		> * {
			position: absolute;
			scale: calc(1 + max((var(--_r-count) - 20), 0) * 0.1);
			transition: all 0.2s ease-out;
			width: 20rem;
			height: 20rem;
		}
	}
}

@keyframes tilt-shaking {
	0% {
		rotate: 0deg;
	}

	25% {
		rotate: calc(1deg * (var(--_r-count) - 20));
	}

	50% {
		rotate: 0deg;
	}

	75% {
		rotate: calc(-1deg * (var(--_r-count) - 20));
	}

	100% {
		rotate: 0deg;
	}
}

@keyframes translate-x-shaking {
	0% {
		translate: 0;
	}

	25% {
		translate: calc(2px * (var(--_r-count) - 20));
	}

	50% {
		translate: 0;
	}

	75% {
		translate: calc(-2px * (var(--_r-count) - 20));
	}

	100% {
		translate: 0;
	}
}

@keyframes translate-y-shaking {
	0% {
		transform: translateY(0);
	}

	25% {
		transform: translateY(calc(2px * (var(--_r-count) - 20)));
	}

	50% {
		transform: translateY(0);
	}

	75% {
		transform: translateY(calc(-2px * (var(--_r-count) - 20)));
	}

	100% {
		transform: translateY(0);
	}
}

.pride-backdrop {
	background-image: linear-gradient(to right, #c20732, #f57203, #ffd632, #21ca8b, #2f9ff2, #e420fc);
	mask-image: linear-gradient(to bottom, rgba(0, 0, 0, 1), rgba(0, 0, 0, 0) 80%);
	height: 30rem;
	opacity: 0;
	transition: opacity 1s ease;
}

.pride-backdrop.shown {
	opacity: 0.08;
}

.light-mode .pride-backdrop.shown,
.light .pride-backdrop.shown {
	opacity: 0.15;
}

html.festive {
	&.light-mode,
	&.light {
		--color-brand: #1f7a45;
		--color-brand-highlight: rgba(31, 122, 69, 0.2);
		--color-brand-shadow: rgba(31, 122, 69, 0.7);
	}

	&.dark-mode,
	&.oled-mode {
		--color-brand: #2f9e5b;
		--color-brand-highlight: rgba(47, 158, 91, 0.25);
		--color-brand-shadow: rgba(47, 158, 91, 0.7);
	}
}

html.festive
	:is(
		.card,
		.universal-card,
		.card-shadow.rounded-2xl,
		.rounded-2xl.bg-bg-raised:has(> button.button-animation),
		.project-card-container,
		.home-card,
		.join-panel,
		.live-card
	):not(
		:is(
				.card,
				.universal-card,
				.card-shadow,
				.project-card-container,
				.home-card,
				.join-panel,
				.live-card
			)
			*
	) {
	position: relative;

	&::before,
	&::after {
		content: '';
		position: absolute;
		top: -2px;
		left: 12px;
		right: 12px;
		z-index: 1;
		height: 22px;
		pointer-events: none;
		background-repeat: round no-repeat;
		background-size: 240px 22px;
	}

	&::before {
		background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='240' height='22'%3E%3Cpath d='M0 2Q13 8.75 26 1.5Q42 11.00 58 2.5Q69 7.85 80 1.2Q97.5 11.70 115 2.2Q126.5 8.90 138 1.6Q154 10.50 170 2.4Q183.5 8.35 197 1.3Q209 9.15 221 2Q230.5 8.00 240 2' fill='none' stroke='%236fa877' stroke-width='1.75'/%3E%3Cg transform='rotate(-6 13 5.25)'%3E%3Crect x='11' y='3.75' width='4' height='4' rx='.6' fill='%23c9ced6'/%3E%3Cpath d='M10 7.75C8.5 11.25 11.5 16.75 13 17.75C14.5 16.75 17.5 11.25 16 7.75Z' fill='%23e5484d'/%3E%3Cellipse cx='11.8' cy='10.75' rx='.8' ry='1.8' fill='%23fff' fill-opacity='.45'/%3E%3C/g%3E%3Cg transform='rotate(4 42 6.50)'%3E%3Crect x='40' y='5.00' width='4' height='4' rx='.6' fill='%23c9ced6'/%3E%3Cpath d='M39 9.00C37.5 12.50 40.5 18.00 42 19.00C43.5 18.00 46.5 12.50 45 9.00Z' fill='%232f9e5b'/%3E%3Cellipse cx='40.8' cy='12.00' rx='.8' ry='1.8' fill='%23fff' fill-opacity='.45'/%3E%3C/g%3E%3Cg transform='rotate(7 97.5 6.70)'%3E%3Crect x='95.5' y='5.20' width='4' height='4' rx='.6' fill='%23c9ced6'/%3E%3Cpath d='M94.5 9.20C93 12.70 96 18.20 97.5 19.20C99 18.20 102 12.70 100.5 9.20Z' fill='%23e5484d'/%3E%3Cellipse cx='96.3' cy='12.20' rx='.8' ry='1.8' fill='%23fff' fill-opacity='.45'/%3E%3C/g%3E%3Cg transform='rotate(3 154 6.25)'%3E%3Crect x='152' y='4.75' width='4' height='4' rx='.6' fill='%23c9ced6'/%3E%3Cpath d='M151 8.75C149.5 12.25 152.5 17.75 154 18.75C155.5 17.75 158.5 12.25 157 8.75Z' fill='%232f9e5b'/%3E%3Cellipse cx='152.8' cy='11.75' rx='.8' ry='1.8' fill='%23fff' fill-opacity='.45'/%3E%3C/g%3E%3Cg transform='rotate(-7 183.5 5.10)'%3E%3Crect x='181.5' y='3.60' width='4' height='4' rx='.6' fill='%23c9ced6'/%3E%3Cpath d='M180.5 7.60C179 11.10 182 16.60 183.5 17.60C185 16.60 188 11.10 186.5 7.60Z' fill='%23e5484d'/%3E%3Cellipse cx='182.3' cy='10.60' rx='.8' ry='1.8' fill='%23fff' fill-opacity='.45'/%3E%3C/g%3E%3Cg transform='rotate(-2 230.5 5.00)'%3E%3Crect x='228.5' y='3.50' width='4' height='4' rx='.6' fill='%23c9ced6'/%3E%3Cpath d='M227.5 7.50C226 11.00 229 16.50 230.5 17.50C232 16.50 235 11.00 233.5 7.50Z' fill='%232f9e5b'/%3E%3Cellipse cx='229.3' cy='10.50' rx='.8' ry='1.8' fill='%23fff' fill-opacity='.45'/%3E%3C/g%3E%3C/svg%3E");
	}

	&::after {
		background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='240' height='22'%3E%3Cg transform='rotate(-3 69 4.85)'%3E%3Crect x='67' y='3.35' width='4' height='4' rx='.6' fill='%23c9ced6'/%3E%3Cpath d='M66 7.35C64.5 10.85 67.5 16.35 69 17.35C70.5 16.35 73.5 10.85 72 7.35Z' fill='%23f2c14e'/%3E%3Cellipse cx='67.8' cy='10.35' rx='.8' ry='1.8' fill='%23fff' fill-opacity='.45'/%3E%3C/g%3E%3Cg transform='rotate(-5 126.5 5.40)'%3E%3Crect x='124.5' y='3.90' width='4' height='4' rx='.6' fill='%23c9ced6'/%3E%3Cpath d='M123.5 7.90C122 11.40 125 16.90 126.5 17.90C128 16.90 131 11.40 129.5 7.90Z' fill='%23f2c14e'/%3E%3Cellipse cx='125.3' cy='10.90' rx='.8' ry='1.8' fill='%23fff' fill-opacity='.45'/%3E%3C/g%3E%3Cg transform='rotate(5 209 5.40)'%3E%3Crect x='207' y='3.90' width='4' height='4' rx='.6' fill='%23c9ced6'/%3E%3Cpath d='M206 7.90C204.5 11.40 207.5 16.90 209 17.90C210.5 16.90 213.5 11.40 212 7.90Z' fill='%23f2c14e'/%3E%3Cellipse cx='207.8' cy='10.90' rx='.8' ry='1.8' fill='%23fff' fill-opacity='.45'/%3E%3C/g%3E%3C/svg%3E");
		animation: festive-twinkle 2.4s ease-in-out infinite;
	}
}

html.festive .modal-container > .modal-body {
	overflow: visible;
}

html.festive
	.group\/input:is(
		:has(path[d^='m21 21-6-6']),
		:has(path[d^='M21 21L15 15']),
		:has(input[type='search']),
		:has(input[inputmode='search'])
	) {
	position: relative;
}

html.festive
	.group\/input:is(
		:has(path[d^='m21 21-6-6']),
		:has(path[d^='M21 21L15 15']),
		:has(input[type='search']),
		:has(input[inputmode='search'])
	),
html.festive .modal-container > .modal-body {
	border-color: rgba(170, 205, 255, 0.35);

	&::before,
	&::after {
		content: '';
		position: absolute;
		pointer-events: none;
	}

	&::before {
		top: -11px;
		left: 12px;
		right: 12px;
		z-index: 1;
		height: 13px;
		mask-image: linear-gradient(
			to right,
			transparent,
			#000 18px,
			#000 calc(100% - 18px),
			transparent
		);
		background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='200' height='13'%3E%3Cpath d='M0 6C6 6 10 6 18 6C26 6 30 3 40 3C50 3 54 7 64 7C70 7 74 5 82 5C92 5 96 8 104 8C112 8 118 2 130 2C142 2 146 6 156 6C164 6 170 4 180 5C188 6 194 6 200 6L200 10L150 10Q148 13 146 10L60 10Q59 12 58 10L0 10Z' fill='%23eef4ff'/%3E%3C/svg%3E");
		background-repeat: round no-repeat;
		background-size: 200px 13px;
	}

	&::after {
		inset: -1px;
		border-radius: inherit;
		box-shadow: 0 -4px 0 0 #eef4ff;
	}
}

html.festive
	.accordion-content
	.group\/input:is(
		:has(path[d^='m21 21-6-6']),
		:has(path[d^='M21 21L15 15']),
		:has(input[type='search']),
		:has(input[inputmode='search'])
	) {
	margin-top: 14px;
}

html.festive .progress-bar {
	background-color: #e5484d !important;
	background-image: repeating-linear-gradient(-45deg, #e5484d 0 6px, #f4f8ff 6px 12px) !important;
}

html.festive [role='progressbar']:has(> .progress-bar) {
	background: repeating-linear-gradient(
		-45deg,
		rgba(229, 72, 77, 0.35) 0 6px,
		rgba(244, 248, 255, 0.2) 6px 12px
	) !important;
}

html.festive .modrinth-loading-bar {
	background: repeating-linear-gradient(-45deg, #e5484d 0 8px, #f4f8ff 8px 16px) !important;
}

html.festive .festive-snowcap {
	position: relative;
	border: 1px solid rgba(170, 205, 255, 0.35) !important;
	border-radius: 14px !important;
	box-shadow: none !important;

	&::after {
		content: '';
		position: absolute;
		inset: 0 -1px -1px;
		border-radius: inherit;
		box-shadow: 0 -4px 0 0 #eef4ff;
		pointer-events: none;
	}
}

.festive-snow-lumps {
	display: none;
}

html.festive .festive-snow-lumps {
	display: block;
	position: absolute;
	top: -11px;
	left: 12px;
	right: 12px;
	z-index: 1;
	height: 13px;
	pointer-events: none;
	mask-image: linear-gradient(
		to right,
		transparent,
		#000 18px,
		#000 calc(100% - 18px),
		transparent
	);
	background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='200' height='13'%3E%3Cpath d='M0 6C6 6 10 6 18 6C26 6 30 3 40 3C50 3 54 7 64 7C70 7 74 5 82 5C92 5 96 8 104 8C112 8 118 2 130 2C142 2 146 6 156 6C164 6 170 4 180 5C188 6 194 6 200 6L200 10L150 10Q148 13 146 10L60 10Q59 12 58 10L0 10Z' fill='%23eef4ff'/%3E%3C/svg%3E");
	background-repeat: round no-repeat;
	background-size: 200px 13px;
}

html.festive .main-header-strong {
	background-image: linear-gradient(180deg, #8fdcae 0%, var(--color-brand) 60%);
}

@keyframes festive-twinkle {
	50% {
		opacity: 0.3;
	}
}

@media (prefers-reduced-motion: reduce) {
	html.festive
		:is(
			.card,
			.universal-card,
			.card-shadow.rounded-2xl,
			.rounded-2xl.bg-bg-raised:has(> button.button-animation),
			.project-card-container,
			.home-card,
			.join-panel,
			.live-card
		):not(
			:is(
					.card,
					.universal-card,
					.card-shadow,
					.project-card-container,
					.home-card,
					.join-panel,
					.live-card
				)
				*
		)::after {
		animation: none;
	}
}
</style>
