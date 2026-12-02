<script lang="ts">
    let {
        value,
        interactive = false,
        onSelect,
    }: { value: number; interactive?: boolean; onSelect?: (level: number) => void } = $props();
</script>

<div class="flex items-center gap-0.5" role={interactive ? 'radiogroup' : undefined} aria-label="Niveau d'envie : {value}/5">
    {#each [1, 2, 3, 4, 5] as level (level)}
        {#if interactive}
            <button
                type="button"
                role="radio"
                aria-checked={level === value}
                aria-label="{level}/5"
                onclick={() => onSelect?.(level)}
                class="text-xl leading-none transition-colors {level <= value ? 'text-amber-500' : 'text-stone-300'} hover:text-amber-400"
            >
                ★
            </button>
        {:else}
            <span class="text-sm leading-none {level <= value ? 'text-amber-500' : 'text-stone-300'}" aria-hidden="true">★</span>
        {/if}
    {/each}
</div>
