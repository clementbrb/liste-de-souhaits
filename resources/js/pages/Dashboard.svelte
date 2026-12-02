<script lang="ts">
    import { Link, router, usePage } from '@inertiajs/svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import GiftCard from '@/components/GiftCard.svelte';
    import { formatDate } from '@/lib/format';
    import type { Gift, Member, SharedProps } from '@/types';

    interface Props {
        members: Member[];
        my_available: number;
        days_until_christmas: number;
    }

    let { members, my_available, days_until_christmas }: Props = $props();

    const page = usePage<SharedProps>();
    const me = $derived(page.props.auth?.user);

    let collapsed = $state<Record<number, boolean>>({});
    let confirm = $state<{ message: string; action: () => void } | null>(null);

    function toggleMember(id: number) {
        collapsed[id] = !collapsed[id];
    }

    function expandAll() {
        collapsed = {};
    }

    function collapseAll() {
        collapsed = Object.fromEntries(members.map((member) => [member.id, true]));
    }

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
    <title>Accueil — Liste de Noël</title>
</svelte:head>

<AppLayout>
    <div class="space-y-8">
        <section class="rounded-2xl bg-red-700 p-6 text-center text-white shadow">
            {#if days_until_christmas > 0}
                <p class="text-3xl font-bold">J-{days_until_christmas}</p>
                <p class="mt-1 text-sm text-red-100">avant le prochain Noël</p>
            {:else}
                <p class="text-3xl font-bold">C'est Noël !</p>
                <p class="mt-1 text-sm text-red-100">Joyeux Noël à toute la famille</p>
            {/if}
        </section>

        <section class="rounded-2xl bg-white p-6 shadow">
            <h2 class="text-lg font-semibold">Ma liste</h2>
            <p class="mt-1 text-sm text-stone-600">{my_available} idée(s) de cadeaux sur ta liste.</p>
            <Link href="/my-gifts" viewTransition class="mt-3 inline-block rounded-lg bg-red-700 px-4 py-2 text-sm font-semibold text-white hover:bg-red-800">
                Gérer ma liste de cadeaux
            </Link>
        </section>

        <section class="space-y-6">
            <div class="flex items-center justify-between">
                <div>
                    <h2 class="text-lg font-semibold">Les cadeaux des autres membres</h2>
                    <p class="text-sm text-stone-500">Indique directement ici ce que tu as acheté pour éviter les doublons.</p>
                </div>
                <div class="flex gap-2 text-xs">
                    <button onclick={expandAll} class="rounded-lg border border-stone-300 px-3 py-1.5 text-stone-600 hover:bg-stone-100">
                        Tout déplier
                    </button>
                    <button onclick={collapseAll} class="rounded-lg border border-stone-300 px-3 py-1.5 text-stone-600 hover:bg-stone-100">
                        Tout replier
                    </button>
                </div>
            </div>

            {#each members as member (member.id)}
                <div class="rounded-2xl bg-white p-5 shadow">
                    <button onclick={() => toggleMember(member.id)} class="flex w-full items-center justify-between text-left">
                        <h3 class="font-semibold text-red-800">{member.name}</h3>
                        <span class="text-xs text-stone-500">{collapsed[member.id] ? 'Déplier ▸' : 'Replier ▾'}</span>
                    </button>
                    {#if !collapsed[member.id]}
                        <ul class="mt-3 space-y-3">
                            {#each member.gifts as gift (gift.id)}
                                <li class="rounded-xl border border-stone-100 p-3">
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
                                <li class="text-sm text-stone-500">{member.name} n'a aucune idée de cadeau disponible pour l'instant.</li>
                            {/each}
                        </ul>
                    {/if}
                </div>
            {/each}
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
