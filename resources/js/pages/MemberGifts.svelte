<script lang="ts">
    import { Link, router, usePage } from '@inertiajs/svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import GiftCard from '@/components/GiftCard.svelte';
    import GiftListSkeleton from '@/components/GiftListSkeleton.svelte';
    import { formatDate } from '@/lib/format';
    import type { Gift, SharedProps, User } from '@/types';

    interface Props {
        member: User;
        gifts?: Gift[];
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
            message: 'Remettre ce souhait comme non acheté ?',
            action: () => router.post(`/gifts/${gift.id}/unpurchased`, {}, { viewTransition: true }),
        };
    }

    function askChat(gift: Gift) {
        router.post(`/gifts/${gift.id}/chat`, {}, { viewTransition: true });
    }
</script>

<svelte:head>
    <title>Liste de {member.name} — Liste de Noël</title>
</svelte:head>

<AppLayout>
    <div class="space-y-8">
        <header>
            <h1 class="text-2xl font-bold text-primary">Liste de {member.name}</h1>
            <p class="text-sm text-base-content/60">Indique ici ce que tu as acheté pour éviter les doublons.</p>
        </header>

        {#if gifts === undefined}
            <GiftListSkeleton />
        {:else}
        <ul class="space-y-4">
            {#each gifts as gift (gift.id)}
                <li class="card bg-base-100 shadow-sm">
                    <div class="card-body p-5">
                        <GiftCard {gift}>
                            {#snippet actions()}
                                {#if gift.status === 'purchased'}
                                    <span class="badge badge-soft badge-success">
                                        {gift.purchaser?.name ?? "quelqu'un"} s'en occupe{gift.purchased_at ? ` le ${formatDate(gift.purchased_at)}` : ''}
                                    </span>
                                    {#if gift.purchased_by === me?.id}
                                        <div class="mt-2">
                                            <button onclick={() => askUnmark(gift)} class="btn btn-ghost btn-xs">
                                                Annuler mon achat
                                            </button>
                                        </div>
                                    {/if}
                                {:else}
                                    <div class="aura">
                                        <button onclick={() => markPurchased(gift)} class="btn btn-xs">
                                            Je m'occupe de ce souhait
                                        </button>
                                    </div>
                                {/if}
                                <div class="mt-2">
                                    {#if gift.conversation}
                                        <Link href={`/conversations/${gift.conversation.id}`} viewTransition class="btn btn-soft btn-secondary btn-xs">
                                            Discussion en cours
                                        </Link>
                                    {:else}
                                        <button onclick={() => askChat(gift)} class="btn btn-ghost btn-xs">
                                            Discuter anonymement de ce souhait
                                        </button>
                                    {/if}
                                </div>
                            {/snippet}
                        </GiftCard>
                    </div>
                </li>
            {:else}
                <li class="card bg-base-100 p-5 text-sm text-base-content/50 shadow-sm">
                    {member.name} n'a aucun souhait disponible pour l'instant.
                </li>
            {/each}
        </ul>
        {/if}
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
