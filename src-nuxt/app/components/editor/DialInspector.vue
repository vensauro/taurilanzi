<script setup lang="ts">
import { commands } from '~/ipc/bindings'
import type { Action, Dial } from '~/types/engine'

const props = defineProps<{ page: string, index: number }>()

const { snapshot } = useEngine()

const EMPTY: Dial = {
  press: [],
  rotate_left: [],
  rotate_right: [],
  press_rotate_left: [],
  press_rotate_right: [],
}

const dial = computed<Dial>(() => {
  const page = snapshot.value?.pages.find(p => p.id === props.page)
  const stored = page?.dials?.[props.index]
  return {
    press: stored?.press ? [...stored.press] : [],
    rotate_left: stored?.rotate_left ? [...stored.rotate_left] : [],
    rotate_right: stored?.rotate_right ? [...stored.rotate_right] : [],
    press_rotate_left: stored?.press_rotate_left ? [...stored.press_rotate_left] : [],
    press_rotate_right: stored?.press_rotate_right ? [...stored.press_rotate_right] : [],
  }
})

async function update(field: keyof Dial, actions: Action[]) {
  const next: Dial = { ...EMPTY, ...dial.value, [field]: actions }
  const isEmpty = !next.press?.length
    && !next.rotate_left?.length
    && !next.rotate_right?.length
    && !next.press_rotate_left?.length
    && !next.press_rotate_right?.length
  if (isEmpty) {
    await commands.clearDial(props.page, props.index)
  }
  else {
    await commands.setDial(props.page, props.index, next)
  }
}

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
        <ActionList :model-value="dial.press ?? []" :page="props.page" @update:model-value="update('press', $event)" />
      </section>

      <section class="flex flex-col gap-2">
        <h3 class="text-xs font-medium text-muted-foreground">
          Rotate right (CW)
        </h3>
        <ActionList :model-value="dial.rotate_right ?? []" :page="props.page" @update:model-value="update('rotate_right', $event)" />
      </section>

      <section class="flex flex-col gap-2">
        <h3 class="text-xs font-medium text-muted-foreground">
          Rotate left (CCW)
        </h3>
        <ActionList :model-value="dial.rotate_left ?? []" :page="props.page" @update:model-value="update('rotate_left', $event)" />
      </section>

      <section class="flex flex-col gap-2">
        <h3 class="text-xs font-medium text-muted-foreground">
          Press + rotate right (CW)
        </h3>
        <ActionList :model-value="dial.press_rotate_right ?? []" :page="props.page" @update:model-value="update('press_rotate_right', $event)" />
      </section>

      <section class="flex flex-col gap-2">
        <h3 class="text-xs font-medium text-muted-foreground">
          Press + rotate left (CCW)
        </h3>
        <ActionList :model-value="dial.press_rotate_left ?? []" :page="props.page" @update:model-value="update('press_rotate_left', $event)" />
      </section>
    </div>
  </aside>
</template>
