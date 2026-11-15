<template>
	<ShieldUserIcon
		v-if="role === 'admin' || role === 'moderator'"
		v-tooltip="formatMessage(messages.modrinthTeamLabel)"
		role="img"
		class="size-4 shrink-0 !text-blue"
	/>
</template>

<script setup lang="ts">
import type { Labrinth } from '@modrinth/api-client'
import { ShieldUserIcon } from '@modrinth/assets'

import { defineMessages, useVIntl } from '#ui/composables/i18n'

defineProps<{
	role?: Labrinth.Users.v2.Role | null
}>()

const { formatMessage } = useVIntl()

const messages = defineMessages({
	modrinthTeamLabel: {
		id: 'user.role.staff',
		defaultMessage: 'Staff Team',
	},
})
</script>
