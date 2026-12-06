<script lang="ts">
    import { Link, router, usePage } from '@inertiajs/svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import GiftCard from '@/components/GiftCard.svelte';
    import GiftListSkeleton from '@/components/GiftListSkeleton.svelte';
    import { formatDate } from '@/lib/format';
    import type { Gift, Member, SharedProps } from '@/types';

    interface Props {
        members?: Member[];
        my_gifts?: Gift[];
        days_until_christmas: number;
    }

    let { members, my_gifts, days_until_christmas }: Props = $props();

    const page = usePage<SharedProps>();
    const me = $derived(page.props.auth?.user);

    // Pendant le tutoriel, si aucun membre n'a encore de souhait, on affiche des exemples fictifs.
    const showDemo = $derived(me != null && !me.has_seen_tutorial && members !== undefined && members.every((member) => member.gifts.length === 0));

    const demoGifts: Gift[] = [
        {
            id: -1,
            user_id: 0,
            name: 'Un livre de recettes italiennes',
            description: 'Édition récente, couverture rigide',
            url: null,
            condition: 'neuf',
            price: '25 €',
            desire_level: 4,
            status: 'available',
            purchased_by: null,
            purchased_at: null,
            received_at: null,
            created_at: '2026-12-01T10:00:00.000Z',
            updated_at: '2026-12-01T10:00:00.000Z',
        },
        {
            id: -2,
            user_id: 0,
            name: 'Une paire de gants en laine',
            description: 'Taille M, couleur bordeaux',
            url: null,
            condition: null,
            price: '15-20 €',
            desire_level: 5,
            status: 'available',
            purchased_by: null,
            purchased_at: null,
            received_at: null,
            created_at: '2026-12-02T18:30:00.000Z',
            updated_at: '2026-12-02T18:30:00.000Z',
        },
    ];

    let collapsed = $state<Record<number, boolean>>({});
    let confirm = $state<{ message: string; action: () => void } | null>(null);

    function toggleMember(id: number) {
        collapsed[id] = !collapsed[id];
    }

    function expandAll() {
        collapsed = {};
    }

    function collapseAll() {
        collapsed = Object.fromEntries((members ?? []).map((member) => [member.id, true]));
    }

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
    <title>Accueil — Liste de Noël</title>
</svelte:head>

<AppLayout>
    <div class="space-y-8">
        <section class="rounded-box bg-primary p-6 text-center text-primary-content shadow-lg">
            {#if days_until_christmas > 0}
                <p class="font-serif text-4xl font-bold">J-{days_until_christmas}</p>
                <p class="mt-1 text-sm text-primary-content/80">avant le prochain Noël</p>
            {:else}
                <p class="font-serif text-4xl font-bold">C'est Noël !</p>
                <p class="mt-1 text-sm text-primary-content/80">Joyeux Noël à toute la famille</p>
            {/if}
        </section>

        <section id="tour-my-list" class="card bg-base-100 shadow-sm">
            <div class="card-body p-6">
                <div class="flex items-center justify-between gap-4">
                    <div>
                        <h2 class="card-title">Ma liste</h2>
                        {#if my_gifts !== undefined}
                            <p class="text-sm text-base-content/70">{my_gifts.length} {my_gifts.length > 1 ? 'souhaits' : 'souhait'} sur ta liste.</p>
                        {/if}
                    </div>
                    <Link href="/my-gifts" id="tour-manage-list" viewTransition class="btn btn-primary btn-sm">Gérer ma liste</Link>
                </div>
                {#if my_gifts === undefined}
                    <div class="mt-4">
                        <GiftListSkeleton count={2} />
                    </div>
                {:else}
                <ul class="mt-4 space-y-3">
                    {#each my_gifts as gift (gift.id)}
                        <li class="rounded-box border border-base-300 bg-base-100 p-3">
                            <GiftCard {gift} />
                        </li>
                    {:else}
                        <li class="text-sm text-base-content/50">Aucun souhait pour l'instant. Ajoute-en un via « Gérer ma liste ».</li>
                    {/each}
                </ul>
                {/if}
            </div>
        </section>

        <section class="space-y-6">
            <div id="tour-others" class="flex items-center justify-between gap-4">
                <div>
                    <h2 class="text-lg font-semibold">Les souhaits des autres membres</h2>
                    <p class="text-sm text-base-content/60">Indique directement ici ce que tu as acheté pour éviter les doublons.</p>
                </div>
                <div class="flex gap-2 text-xs">
                    <button onclick={expandAll} class="btn btn-outline btn-xs">Tout déplier</button>
                    <button onclick={collapseAll} class="btn btn-outline btn-xs">Tout replier</button>
                </div>
            </div>

            {#if members === undefined}
                <GiftListSkeleton />
            {:else}
            {#each members as member (member.id)}
                <div class="card bg-base-100 shadow-sm">
                    <div class="card-body p-5">
                        <button onclick={() => toggleMember(member.id)} class="flex w-full items-center justify-between text-left">
                            <h3 class="font-semibold text-primary">{member.name}</h3>
                            <span class="text-xs text-base-content/50">{collapsed[member.id] ? 'Déplier ▸' : 'Replier ▾'}</span>
                        </button>
                        {#if !collapsed[member.id]}
                            <ul class="mt-3 space-y-3">
                                {#each member.gifts as gift (gift.id)}
                                    <li class="rounded-box border border-base-300 bg-base-100 p-3">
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
                                    </li>
                                {:else}
                                    <li class="text-sm text-base-content/50">{member.name} n'a aucun souhait disponible pour l'instant.</li>
                                {/each}
                            </ul>
                        {/if}
                    </div>
                </div>
            {/each}
            {/if}

            {#if showDemo}
                <div class="card bg-base-100 shadow-sm">
                    <div class="card-body p-5">
                        <h3 class="font-semibold text-primary">
                            Exemples de souhaits
                            <span class="badge badge-soft badge-accent badge-sm ml-1 align-middle">démo</span>
                        </h3>
                        <ul class="mt-3 space-y-3">
                            {#each demoGifts as gift (gift.id)}
                                <li class="rounded-box border border-dashed border-base-300 bg-base-100 p-3">
                                    <GiftCard {gift}>
                                        {#snippet actions()}
                                            <div class="aura">
                                                <button class="btn btn-xs" disabled>Je m'occupe de ce souhait</button>
                                            </div>
                                            <div class="mt-2">
                                                <button class="btn btn-ghost btn-xs" disabled>Discuter anonymement de ce souhait</button>
                                            </div>
                                        {/snippet}
                                    </GiftCard>
                                </li>
                            {/each}
                        </ul>
                        <p class="mt-2 text-xs text-base-content/50">
                            Ces souhaits sont fictifs : ils disparaissent dès que les membres ajoutent les leurs.
                        </p>
                    </div>
                </div>
            {/if}
        </section>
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
