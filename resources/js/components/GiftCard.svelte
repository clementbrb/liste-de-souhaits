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
        <p class="text-xs text-base-content/50">Ajouté le {formatDate(gift.created_at)}</p>
        {#if gift.description}
            <p class="mt-1 text-sm text-base-content/70">{gift.description}</p>
        {/if}
        <div class="mt-2 flex flex-wrap gap-2 text-xs">
            <span class="badge badge-soft badge-warning inline-flex items-center gap-1.5">
                Envie
                <Stars value={gift.desire_level} />
            </span>
            {#if gift.condition}
                <span class="badge badge-soft">{gift.condition}</span>
            {/if}
            {#if gift.price}
                <span class="badge badge-soft">{gift.price}</span>
            {/if}
            {#if gift.url}
                <a href={gift.url} target="_blank" rel="noopener" class="badge badge-soft badge-primary hover:badge-primary-focus">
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
