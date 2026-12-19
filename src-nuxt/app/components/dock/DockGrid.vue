<script setup lang="ts">
const KEY_COUNT = 13
const WIDE_KEY = 13
const PHYSICAL_BUTTONS = [15, 16]
const DIALS = [17, 18, 19]
/** The D200 panel is 1220 px wide: 196 px keys separated by 60 px gaps, no outer margin. */
const GAP = 'calc(100cqw * 60 / 1220)'

const props = defineProps<{ page: string, selected?: number | null, compact?: boolean }>()
const emit = defineEmits<{ select: [index: number] }>()
defineSlots<{
  header?: () => unknown
  key?: (props: { index: number }) => unknown
}>()

const { snapshot, pressed, keyImageUrl } = useEngine()

const keys = computed(() => [...Array(KEY_COUNT).keys(), WIDE_KEY])
const page = computed(() => snapshot.value?.pages.find(p => p.id === props.page))
const onDock = computed(() => snapshot.value?.path.at(-1) === props.page)
</script>

<template>
  <div
    class="relative w-full bg-black shadow-xl ring-1 ring-white/10"
    :class="props.compact ? 'rounded-2xl px-[4%] pt-[2.5%] pb-[4%]' : 'rounded-2xl p-[4%]'"
  >
    <slot name="header" />
    <div class="@container">
      <div class="grid grid-cols-5" :style="{ gap: GAP }">
        <DockKey
          v-for="index in keys"
          :key="index"
          :page="props.page"
          :index="index"
          :wide="index === WIDE_KEY"
          :image-url="keyImageUrl(props.page, index)"
          :stored="page?.keys[index]"
          :pressed="onDock && pressed.has(index)"
          :selected="props.selected === index"
          :compact="props.compact"
          @select="emit('select', $event)"
        >
          <slot name="key" :index="index" />
        </DockKey>
      </div>
    </div>
    <div
      class="mt-[4%] flex items-center justify-between border-t border-white/10 pt-[3.5%]"
      :class="props.compact ? 'gap-2' : 'gap-4'"
    >
      <div class="flex items-center gap-3">
        <button
          v-for="idx in PHYSICAL_BUTTONS"
          :key="idx"
          type="button"
          class="flex h-8 w-8 items-center justify-center rounded-full border border-white/15 bg-zinc-900 text-[10px] font-medium text-zinc-400 transition hover:border-white/40 hover:text-white"
          :class="props.selected === idx ? 'ring-2 ring-sky-400' : ''"
          :title="`Physical Button ${idx - 14}`"
          @click="emit('select', idx)"
        >
          B{{ idx - 14 }}
        </button>
      </div>
      <div class="flex items-center gap-4">
        <button
          v-for="idx in DIALS"
          :key="idx"
          type="button"
          class="flex h-9 w-9 items-center justify-center rounded-full border-2 border-white/20 bg-gradient-to-b from-zinc-700 to-zinc-900 text-[10px] font-medium text-zinc-300 shadow-inner transition hover:border-white/50 hover:text-white"
          :class="props.selected === idx ? 'ring-2 ring-sky-400' : ''"
          :title="`Knob ${idx - 16}`"
          @click="emit('select', idx)"
        >
          K{{ idx - 16 }}
        </button>
      </div>
    </div>
  </div>
</template>
