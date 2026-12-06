import dayjs from 'dayjs'

export type Product = 'web'

export type VersionEntry = {
	date: dayjs.Dayjs
	product: Product
	version?: string
	body: string
}

const VERSIONS: VersionEntry[] = [
	{
		date: `2026-12-06T22:00:00Z`,
		product: 'web',
		body: `## Website notifications in game
- When you join the server, you'll see how many website notifications you have unread, with the newest one and a link to open it.
- New notifications pop up in chat while you're playing, like your shop being approved or staff messaging you about it.
- Staff now get alerts in game for new shop submissions, replies and reports, so reviews should be quicker.`,
	},
	{
		date: `2026-12-06T17:00:00Z`,
		product: 'web',
		body: `## Christmas on the website
The site is dressed up for the holidays until Three Kings Day (January 6).
- Snow falls in the background. Click a snowflake to pop it.
- Snow slowly piles up at the bottom of the screen. Scroll to shake it off.
- Christmas lights hang on cards, filters and rule sections.
- Search bars, buttons and pop-ups are capped with snow.
- Store progress bars are candy canes, and the site is evergreen for the season.
- A snowflake takes the crown on the competition podium.
- Not feeling festive? Switch the decorations off with the snowflake toggle in the footer.

### Fixes
- The store page no longer fails to load when nobody has made a purchase yet this month.`,
	},
	{
		date: `2026-11-15T17:00:00Z`,
		product: 'web',
		body: `## Weekly competitions
- New **Competitions** page with every week's podium and how every player placed, season by season.
- Follow the current week live. Standings update every minute.
- Results from earlier seasons are there too, going back to the old spreadsheet.
- The homepage now shows this week's competition and last competition's podium.
- New **Competition Rules** page, linked from the Rules page.

### Other improvements
- New Public Areas page for Season 11, with the nether tunnel and distance to each area's portal.
- Download the Season 10 world map from the Downloads page.
- The Season 11 Nether Tunnel Design Competition is up on the blog.
- On pay what you want store packages, you can now choose how much to pay.
- Player heads now show everyone's real skin instead of Steve.
- The vote leaderboard now recovers on its own after the game server restarts.
- Removed the official server list from the vote page.`,
	},
	{
		date: `2026-11-07T17:00:00Z`,
		product: 'web',
		body: `## The new Vanilla Tyme website

Welcome to the new site for Season 11!

### Shops
- Shop and stall owners can now list their shop on the website, with its own page, coordinates, gallery and description. It's optional.
- List everything you sell, with prices in any currency, sales, and items marked as popular or sold out.
- Sell full shulker boxes and show exactly what's inside.
- Find who sells an item with the **Sells** filter on Discover.
- Open any shop's location straight on the live map.

### Accounts
- Run \`/register\` in-game to create your account, then set your email and password. When shops open.
- Your profile picture is your Minecraft skin.
- Usernames are linked to your Minecraft UUID.

### Everything else
- Server rules, market rules and the vote leaderboard are all on the site.
- Shops are reviewed by staff, including an in-game visit, before they go public.`,
	},
].map((x) => ({ ...x, date: dayjs(x.date) }) as VersionEntry)

export function getChangelog() {
	return VERSIONS
}
