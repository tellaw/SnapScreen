<script lang="ts">
  interface Props {
    label: string;
    value: number;
    min?: number;
    max: number;
    step?: number;
    text: string;
    /** `live` pendant le glissement : rien n'entre dans l'historique. */
    set: (value: number, live: boolean) => void;
  }
  let { label, value, min = 0, max, step = 1, text, set }: Props = $props();
  const share = $derived(((Math.min(max, Math.max(min, value)) - min) / (max - min)) * 100);
</script>

<label>
  <span class="name">{label}</span>
  <input type="range" {min} {max} {step} {value} style="--share:{share}%" oninput={(e) => set(e.currentTarget.valueAsNumber, true)} onchange={(e) => set(e.currentTarget.valueAsNumber, false)} />
  <span class="value">{text}</span>
</label>

<style>
  label {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: 13px;
  }
  .name {
    width: 84px;
    color: var(--soft);
  }
  .value {
    width: 44px;
    text-align: right;
    font-weight: 600;
    color: var(--text);
  }
  input {
    flex: 1;
    min-width: 0;
    height: 18px;
    margin: 0;
    appearance: none;
    background: transparent;
  }
  input::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 2px;
    background: linear-gradient(90deg, #0a6cd6 var(--share), var(--track) var(--share));
  }
  input::-webkit-slider-thumb {
    appearance: none;
    width: 18px;
    height: 18px;
    margin-top: -7px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 4px var(--shadow);
  }
</style>
