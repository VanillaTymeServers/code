import { isFestiveSeason } from '~/helpers/festive'

/** Whether the Christmas look shows: only in season, and only if the visitor hasn't switched it off. */
export function useFestive() {
	const cookie = useCookie<boolean>('festive-hidden', {
		default: () => false,
		maxAge: 60 * 60 * 24 * 365,
		sameSite: 'lax',
	})
	const hidden = useState('festive-hidden', () => cookie.value)
	const inSeason = isFestiveSeason()

	const enabled = computed({
		get: () => inSeason && !hidden.value,
		set: (on: boolean) => {
			hidden.value = !on
			cookie.value = !on
		},
	})

	return { inSeason, enabled }
}
