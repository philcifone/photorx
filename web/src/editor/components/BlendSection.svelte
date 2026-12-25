<script lang="ts">
  // A step's opacity and mask, or a group's (0.16.0), as every app of the
  // family has them (rx-ui's MaskSection). A group's blend the result of
  // all its steps.
  import MaskSection from 'rx-ui/MaskSection.svelte';
  import { app } from '../lib/app.svelte';
  import type { JamGroup, StepState } from '../lib/types';

  let { step, group }: { step?: StepState; group?: JamGroup } = $props();

  const id = $derived(step?.uid ?? group?.id ?? '');
  const opacity = $derived(step ? app.opacity(step) : group ? app.groupOpacity(group) : 1);
</script>

<MaskSection
  host={app}
  {id}
  mask={step ? step.mask : group?.mask}
  {opacity}
  onopacity={(v) => (step ? app.setOpacity(id, v, false) : app.setGroupOpacity(id, v, false))}
  usable={(step ? step.enabled : !group?.off) && !!app.doc}
  what={group ? 'group' : 'step'}
/>
