<script lang="ts">
    import type { Snippet } from 'svelte';
    import Stars from '@/components/Stars.svelte';
    import type { Gift } from '@/types';
    import { formatDate } from '@/lib/format';

    let { gift, actions }: { gift: Gift; actions?: Snippet } = $props();
</script>

<div class="flex items-start justify-between gap-4">
    <div>
        <p class="font-medium">{gift.name}</p>
        <p class="text-xs text-stone-400">Ajouté le {formatDate(gift.created_at)}</p>
        {#if gift.description}
            <p class="mt-1 text-sm text-stone-600">{gift.description}</p>
        {/if}
        <div class="mt-2 flex flex-wrap gap-2 text-xs">
            <span class="inline-flex items-center gap-1.5 rounded-full bg-amber-100 px-2 py-1">
                Envie
                <Stars value={gift.desire_level} />
            </span>
            {#if gift.condition}
                <span class="rounded-full bg-stone-100 px-2 py-1">{gift.condition}</span>
            {/if}
            {#if gift.price}
                <span class="rounded-full bg-stone-100 px-2 py-1">{gift.price}</span>
            {/if}
            {#if gift.url}
                <a href={gift.url} target="_blank" rel="noopener" class="rounded-full bg-stone-100 px-2 py-1 text-red-700 hover:underline">
                    Voir le lien
                </a>
            {/if}
        </div>
    </div>
    {#if actions}
        <div class="shrink-0 text-right">
            {@render actions()}
        </div>
    {/if}
</div>
