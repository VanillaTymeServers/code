/** December through Three Kings Day (January 6), when the site gets its Christmas look. */
export function isFestiveSeason(date = new Date()): boolean {
	return date.getMonth() === 11 || (date.getMonth() === 0 && date.getDate() <= 6)
}
