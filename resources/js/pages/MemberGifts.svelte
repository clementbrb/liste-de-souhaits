<script lang="ts">
    import { router, usePage } from '@inertiajs/svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import GiftCard from '@/components/GiftCard.svelte';
    import { formatDate } from '@/lib/format';
    import type { Gift, SharedProps, User } from '@/types';

    interface Props {
        member: User;
        gifts: Gift[];
    }

    let { member, gifts }: Props = $props();

    const page = usePage<SharedProps>();
    const me = $derived(page.props.auth?.user);

    let confirm = $state<{ message: string; action: () => void } | null>(null);

    function markPurchased(gift: Gift) {
        router.post(`/gifts/${gift.id}/purchased`, {}, { viewTransition: true, onSuccess: () => window.dispatchEvent(new Event('confetti')) });
    }

    function askUnmark(gift: Gift) {
        confirm = {
            message: 'Remettre ce cadeau comme non acheté ?',
            action: () => router.post(`/gifts/${gift.id}/unpurchased`, {}, { viewTransition: true }),
        };
    }
</script>

<svelte:head>
    <title>Liste de {member.name} — Liste de Noël</title>
</svelte:head>

<AppLayout>
    <div class="space-y-8">
        <header class="flex items-center justify-between">
            <div>
                <h1 class="text-2xl font-bold text-red-700">Liste de {member.name}</h1>
                <p class="text-sm text-stone-500">Indique ici ce que tu as acheté pour éviter les doublons.</p>
            </div>
        </header>

        <ul class="space-y-4">
            {#each gifts as gift (gift.id)}
                <li class="rounded-2xl bg-white p-5 shadow">
                    <GiftCard {gift}>
                        {#snippet actions()}
                            {#if gift.status === 'purchased'}
                                <span class="rounded-full bg-green-100 px-3 py-1 text-xs font-medium text-green-800">
                                    Acheté par {gift.purchaser?.name ?? "quelqu'un"}{gift.purchased_at ? ` le ${formatDate(gift.purchased_at)}` : ''}
                                </span>
                                {#if gift.purchased_by === me?.id}
                                    <div class="mt-2">
                                        <button onclick={() => askUnmark(gift)} class="text-xs text-stone-500 hover:text-red-700">
                                            Annuler mon achat
                                        </button>
                                    </div>
                                {/if}
                            {:else}
                                <button
                                    onclick={() => markPurchased(gift)}
                                    class="rounded-lg bg-red-700 px-3 py-1.5 text-xs font-semibold text-white hover:bg-red-800"
                                >
                                    Je m'occupe de cette idée
                                </button>
                            {/if}
                        {/snippet}
                    </GiftCard>
                </li>
            {:else}
                <li class="rounded-2xl bg-white p-5 text-sm text-stone-500 shadow">
                    {member.name} n'a aucune idée de cadeau disponible pour l'instant.
                </li>
            {/each}
        </ul>
    </div>
</AppLayout>

{#if confirm}
    <ConfirmDialog
        message={confirm.message}
        onConfirm={() => {
            confirm?.action();
            confirm = null;
        }}
        onCancel={() => (confirm = null)}
    />
{/if}
