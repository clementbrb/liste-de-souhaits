<script lang="ts">
    let {
        value,
        interactive = false,
        onSelect,
    }: { value: number; interactive?: boolean; onSelect?: (level: number) => void } = $props();
</script>

<!-- Composant rating de DaisyUI : étoiles remplies jusqu'à la valeur, grises au-delà. -->
<div class="rating rating-sm" role={interactive ? 'radiogroup' : undefined} aria-label="Niveau d'envie : {value}/5">
    {#each [1, 2, 3, 4, 5] as level (level)}
        {#if interactive}
            <input
                type="radio"
                name="desire-level"
                value={level}
                aria-label="{level}/5"
                class="mask mask-star bg-warning"
                checked={level === value}
                onchange={() => onSelect?.(level)}
            />
        {:else}
            <input
                type="radio"
                disabled
                aria-label="{level}/5"
                aria-hidden="true"
                tabindex="-1"
                class="mask mask-star bg-warning"
                checked={level === value}
            />
        {/if}
    {/each}
</div>
