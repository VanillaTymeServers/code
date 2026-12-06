<template>
	<div class="snowfall" aria-hidden="true">
		<span
			v-for="flake in flakes"
			:key="flake.key"
			:ref="(el) => setFlakeEl(flake.id, el)"
			class="snowflake"
			:style="flake.style"
		/>
		<span
			v-for="burst in bursts"
			:key="burst.id"
			class="snow-burst"
			:style="{ left: `${burst.x}px`, top: `${burst.y}px` }"
		>
			<span v-for="spark in SPARKS" :key="spark" class="snow-spark" :style="sparkStyle(spark)" />
		</span>
	</div>
	<div
		class="snow-pile"
		:class="{ 'snow-pile--clearing': clearing }"
		:style="{ height: `${pile * PILE_MAX_HEIGHT}px` }"
		aria-hidden="true"
	/>
</template>

<script setup lang="ts">
const FLAKE_COUNT = 40
const PILE_MAX_HEIGHT = 26
const PILE_STEP = 0.015
const PILE_INTERVAL_MS = 2000
const CLICK_RADIUS = 18
const SPARKS = [0, 1, 2, 3, 4, 5]

type Flake = { id: number; key: number; style: Record<string, string> }

const flakes = ref<Flake[]>([])
const bursts = ref<{ id: number; x: number; y: number }[]>([])
const pile = ref(0)
const clearing = ref(false)

const flakeEls = new Map<number, HTMLElement>()
let nextKey = 0
let nextBurst = 0
let pileTimer: ReturnType<typeof setInterval> | undefined

function setFlakeEl(id: number, el: unknown) {
	if (el instanceof HTMLElement) flakeEls.set(id, el)
	else flakeEls.delete(id)
}

function makeFlake(id: number, delay = -Math.random() * 24): Flake {
	const size = 3 + Math.random() * 5
	return {
		id,
		key: nextKey++,
		style: {
			left: `${Math.random() * 100}%`,
			width: `${size}px`,
			height: `${size}px`,
			opacity: `${0.35 + Math.random() * 0.5}`,
			animationDuration: `${10 + Math.random() * 14}s`,
			animationDelay: `${delay}s`,
			'--drift': `${-30 + Math.random() * 60}px`,
		},
	}
}

function sparkStyle(index: number) {
	const angle = (index / SPARKS.length) * Math.PI * 2
	return {
		'--dx': `${Math.cos(angle) * 16}px`,
		'--dy': `${Math.sin(angle) * 16}px`,
	}
}

/** Clicking close to a snowflake pops it into a little burst, and a new one starts falling. */
function onPointerDown(event: PointerEvent) {
	const target = event.target as Element | null
	if (target?.closest('a, button, input, textarea, select, label, [role="button"]')) return

	for (const [id, el] of flakeEls) {
		const rect = el.getBoundingClientRect()
		const dx = event.clientX - (rect.left + rect.width / 2)
		const dy = event.clientY - (rect.top + rect.height / 2)
		if (dx * dx + dy * dy > CLICK_RADIUS * CLICK_RADIUS) continue

		const burstId = nextBurst++
		bursts.value.push({ id: burstId, x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 })
		setTimeout(() => {
			bursts.value = bursts.value.filter((burst) => burst.id !== burstId)
		}, 700)
		flakes.value = flakes.value.map((flake) => (flake.id === id ? makeFlake(id, 0) : flake))
		return
	}
}

/** Scrolling shakes the pile loose, then it starts building up again. */
function onScroll() {
	if (pile.value === 0 || clearing.value) return
	clearing.value = true
	pile.value = 0
	setTimeout(() => {
		clearing.value = false
	}, 600)
}

onMounted(() => {
	flakes.value = Array.from({ length: FLAKE_COUNT }, (_, id) => makeFlake(id))
	pileTimer = setInterval(() => {
		if (!clearing.value) pile.value = Math.min(1, pile.value + PILE_STEP)
	}, PILE_INTERVAL_MS)
	document.addEventListener('pointerdown', onPointerDown)
	window.addEventListener('scroll', onScroll, { passive: true })
})

onBeforeUnmount(() => {
	clearInterval(pileTimer)
	document.removeEventListener('pointerdown', onPointerDown)
	window.removeEventListener('scroll', onScroll)
})
</script>

<style scoped lang="scss">
.snowfall {
	position: fixed;
	inset: 0;
	z-index: -1;
	overflow: hidden;
	pointer-events: none;
}

.snowflake {
	position: absolute;
	top: -10px;
	border-radius: 50%;
	background: #fff;
	animation: snowfall linear infinite;
}

.snow-burst {
	position: absolute;
	width: 0;
	height: 0;
}

.snow-spark {
	position: absolute;
	left: -2px;
	top: -2px;
	width: 4px;
	height: 4px;
	border-radius: 50%;
	background: #fff;
	animation: snow-spark 0.7s ease-out forwards;
}

.snow-pile {
	position: fixed;
	left: 0;
	right: 0;
	bottom: 0;
	z-index: 30;
	pointer-events: none;
	background:
		url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='10'%3E%3Cpath d='M0 10C0 6 8 4 16 5C26 2 36 3 44 6C54 3 64 1 76 4C88 2 98 5 106 6C116 3 128 2 138 5C146 3 154 5 160 7L160 10Z' fill='%23eef4ff'/%3E%3C/svg%3E")
			repeat-x top / 160px 10px,
		linear-gradient(#eef4ff, #eef4ff) no-repeat 0 9px / 100% 100%;
	transition: height 2s linear;
}

.snow-pile--clearing {
	transition: height 0.5s ease-in;
}

:global(.light-mode) .snowflake,
:global(.light) .snowflake,
:global(.light-mode) .snow-spark,
:global(.light) .snow-spark {
	background: #a9bfe0;
}

@keyframes snowfall {
	to {
		transform: translate3d(var(--drift), 105vh, 0);
	}
}

@keyframes snow-spark {
	to {
		transform: translate(var(--dx), var(--dy)) scale(0.3);
		opacity: 0;
	}
}

@media (prefers-reduced-motion: reduce) {
	.snowfall,
	.snow-pile {
		display: none;
	}
}
</style>
