<script setup lang="ts">
import { commands } from '~/ipc/bindings'
import { call } from '~/composables/useEngine'
import type { Dial } from '~/types/engine'

const props = defineProps<{ page: string, index: number }>()

const { snapshot } = useEngine()

function cloneActions(list?: Dial['press']) {
  return list ? JSON.parse(JSON.stringify(list)) : []
}

function readDial(): Dial {
  const page = snapshot.value?.pages.find(p => p.id === props.page)
  const stored = page?.dials?.[props.index]
  return {
    press: cloneActions(stored?.press),
    rotate_left: cloneActions(stored?.rotate_left),
    rotate_right: cloneActions(stored?.rotate_right),
    press_rotate_left: cloneActions(stored?.press_rotate_left),
    press_rotate_right: cloneActions(stored?.press_rotate_right),
  }
}

const draft = ref<Dial>(readDial())
let syncing = false
let saveTimer: ReturnType<typeof setTimeout> | undefined

// Reset draft when switching to another page or knob.
watch(() => [props.page, props.index] as const, () => {
  clearTimeout(saveTimer)
  syncing = true
  draft.value = readDial()
  nextTick(() => {
    syncing = false
  })
})

async function persist(value: Dial) {
  const next: Dial = {
    press: value.press ?? [],
    rotate_left: value.rotate_left ?? [],
    rotate_right: value.rotate_right ?? [],
    press_rotate_left: value.press_rotate_left ?? [],
    press_rotate_right: value.press_rotate_right ?? [],
  }
  const isEmpty = !next.press!.length
    && !next.rotate_left!.length
    && !next.rotate_right!.length
    && !next.press_rotate_left!.length
    && !next.press_rotate_right!.length
  try {
    if (isEmpty) {
      await call(commands.clearDial(props.page, props.index))
    }
    else {
      await call(commands.setDial(props.page, props.index, next))
    }
  }
  catch (err) {
    console.error('Failed to save dial binding:', err)
  }
}

// `ActionList` mutates arrays in place (push/splice/index assignment), so deep watch is required.
watch(draft, (value) => {
  if (syncing) {
    return
  }
  clearTimeout(saveTimer)
  saveTimer = setTimeout(() => {
    void persist(value)
  }, 100)
}, { deep: true })

onBeforeUnmount(() => {
  clearTimeout(saveTimer)
})

const label = computed(() => `Knob ${props.index - 16}`)
</script>

<template>
  <aside class="flex w-96 shrink-0 flex-col overflow-y-auto border-l bg-background p-4">
    <div class="mb-4 flex items-center justify-between">
      <div>
        <h2 class="text-sm font-semibold">
          {{ label }}
        </h2>
        <p class="text-xs text-muted-foreground">
          D200X rotary encoder
        </p>
      </div>
    </div>

    <div class="flex flex-col gap-5">
      <section class="flex flex-col gap-2">
        <h3 class="text-xs font-medium text-muted-foreground">
          Press
        </h3>
        <ActionList v-model="draft.press!" :page="props.page" />
      </section>

      <section class="flex flex-col gap-2">
        <h3 class="text-xs font-medium text-muted-foreground">
          Rotate right (CW)
        </h3>
        <ActionList v-model="draft.rotate_right!" :page="props.page" />
      </section>

      <section class="flex flex-col gap-2">
        <h3 class="text-xs font-medium text-muted-foreground">
          Rotate left (CCW)
        </h3>
        <ActionList v-model="draft.rotate_left!" :page="props.page" />
      </section>

      <section class="flex flex-col gap-2">
        <h3 class="text-xs font-medium text-muted-foreground">
          Press + rotate right (CW)
        </h3>
        <ActionList v-model="draft.press_rotate_right!" :page="props.page" />
      </section>

      <section class="flex flex-col gap-2">
        <h3 class="text-xs font-medium text-muted-foreground">
          Press + rotate left (CCW)
        </h3>
        <ActionList v-model="draft.press_rotate_left!" :page="props.page" />
      </section>
    </div>
  </aside>
</template>
