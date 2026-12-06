<script lang="ts">
    import { Link, router, useForm } from '@inertiajs/svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import GiftCard from '@/components/GiftCard.svelte';
    import GiftListSkeleton from '@/components/GiftListSkeleton.svelte';
    import Stars from '@/components/Stars.svelte';
    import type { Gift } from '@/types';

    interface Props {
        gifts?: Gift[];
        received_gifts?: Gift[];
    }

    let { gifts, received_gifts }: Props = $props();

    const emptyForm = () => ({
        name: '',
        description: '',
        url: '',
        condition: '' as '' | 'neuf' | 'occasion',
        price: '',
        desire_level: 3,
    });

    const form = useForm(emptyForm());
    let editingId = $state<number | null>(null);
    let confirm = $state<{ message: string; action: () => void } | null>(null);

    function submit(e: SubmitEvent) {
        e.preventDefault();
        if (editingId) {
            form.put(`/gifts/${editingId}`, { viewTransition: true, onSuccess: resetForm });
        } else {
            form.post('/gifts', { viewTransition: true, onSuccess: resetForm });
        }
    }

    function edit(gift: Gift) {
        editingId = gift.id;
        form.name = gift.name;
        form.description = gift.description ?? '';
        form.url = gift.url ?? '';
        form.condition = gift.condition ?? '';
        form.price = gift.price ?? '';
        form.desire_level = gift.desire_level;
        form.clearErrors();
    }

    function cancelEdit() {
        resetForm();
    }

    function resetForm() {
        editingId = null;
        form.reset();
        form.clearErrors();
    }

    function askDelete(gift: Gift) {
        confirm = {
            message: 'Supprimer ce souhait ?',
            action: () => router.delete(`/gifts/${gift.id}`, { viewTransition: true }),
        };
    }

    function askReceived(gift: Gift) {
        confirm = {
            message: 'Confirmer que tu as bien reçu ce souhait ?',
            action: () => router.post(`/gifts/${gift.id}/received`, {}, { viewTransition: true, onSuccess: () => window.dispatchEvent(new Event('confetti')) }),
        };
    }
</script>

<svelte:head>
    <title>Ma liste — Liste de Noël</title>
</svelte:head>

<AppLayout>
    <div class="space-y-8">
        {#snippet giftActions(gift: Gift)}
            <div class="flex shrink-0 flex-col items-end gap-2">
                <div class="flex gap-2">
                    <button onclick={() => edit(gift)} class="btn btn-ghost btn-xs">Modifier</button>
                    <button onclick={() => askDelete(gift)} class="btn btn-ghost btn-xs text-error">Supprimer</button>
                </div>
                {#if gift.conversation}
                    <Link href={`/conversations/${gift.conversation.id}`} viewTransition class="btn btn-ghost btn-xs">
                        Ouvrir la conversation
                    </Link>
                {/if}
                <button onclick={() => askReceived(gift)} class="btn btn-secondary btn-xs">
                    Reçu, merci !
                </button>
            </div>
        {/snippet}

        <header>
            <h1 class="text-2xl font-bold text-primary">Ma liste de souhaits</h1>
        </header>

        <section id="tour-add-form" class="card bg-base-100 shadow-sm">
            <div class="card-body p-6">
                <h2 class="card-title">{editingId ? 'Modifier le souhait' : 'Ajouter un souhait'}</h2>
                <form onsubmit={submit} class="mt-4 space-y-4">
                    <div>
                        <label for="name" class="label">
                            <span class="label-text">Nom / courte description *</span>
                        </label>
                        <input id="name" type="text" bind:value={form.name} class="input w-full" />
                        {#if form.errors.name}<span class="text-sm text-error">{form.errors.name}</span>{/if}
                    </div>
                    <div>
                        <label for="description" class="label">
                            <span class="label-text">Description complémentaire (couleur, taille, quantité...)</span>
                        </label>
                        <textarea id="description" rows="2" bind:value={form.description} class="textarea w-full"></textarea>
                        {#if form.errors.description}<span class="text-sm text-error">{form.errors.description}</span>{/if}
                    </div>
                    <div class="grid gap-4 sm:grid-cols-2">
                        <div>
                            <label for="url" class="label">
                                <span class="label-text">Lien URL</span>
                            </label>
                            <input id="url" type="url" bind:value={form.url} placeholder="https://..." class="input w-full" />
                            {#if form.errors.url}<span class="text-sm text-error">{form.errors.url}</span>{/if}
                        </div>
                        <div>
                            <label for="price" class="label">
                                <span class="label-text">Prix ou fourchette de prix</span>
                            </label>
                            <input id="price" type="text" bind:value={form.price} placeholder="ex : 20-30 €" class="input w-full" />
                            {#if form.errors.price}<span class="text-sm text-error">{form.errors.price}</span>{/if}
                        </div>
                    </div>
                    <div class="grid gap-4 sm:grid-cols-2">
                        <div>
                            <label for="condition" class="label">
                                <span class="label-text">Neuf ou d'occasion</span>
                            </label>
                            <select id="condition" bind:value={form.condition} class="select w-full">
                                <option value="">Peu importe</option>
                                <option value="neuf">Neuf</option>
                                <option value="occasion">Occasion</option>
                            </select>
                            {#if form.errors.condition}<span class="text-sm text-error">{form.errors.condition}</span>{/if}
                        </div>
                        <div id="tour-desire-level">
                            <span id="desire_level" class="label">
                                <span class="label-text">Niveau d'envie * (1 à 5)</span>
                            </span>
                            <div class="mt-1">
                                <Stars value={form.desire_level} interactive onSelect={(level) => (form.desire_level = level)} />
                            </div>
                            {#if form.errors.desire_level}<span class="text-sm text-error">{form.errors.desire_level}</span>{/if}
                        </div>
                    </div>
                    <div class="flex gap-3">
                        <button type="submit" disabled={form.processing} class="btn btn-primary">
                            {editingId ? 'Enregistrer' : 'Ajouter'}
                        </button>
                        {#if editingId}
                            <button type="button" onclick={cancelEdit} class="btn btn-ghost">Annuler</button>
                        {/if}
                    </div>
                </form>
            </div>
        </section>

        <section id="tour-gifts-list">
            <h2 class="text-lg font-semibold">Mes souhaits{#if gifts !== undefined} ({gifts.length}){/if}</h2>
            {#if gifts === undefined}
                <div class="mt-4">
                    <GiftListSkeleton />
                </div>
            {:else}
            <ul class="mt-4 space-y-4">
                {#each gifts as gift (gift.id)}
                    <li class="card bg-base-100 shadow-sm">
                        <div class="card-body p-5">
                            <GiftCard {gift}>
                                {#snippet actions()}
                                    {@render giftActions(gift)}
                                {/snippet}
                            </GiftCard>
                        </div>
                    </li>
                {:else}
                    <li class="card bg-base-100 p-5 text-sm text-base-content/50 shadow-sm">
                        Aucun souhait pour l'instant. Ajoute ton premier souhait ci-dessus.
                    </li>
                {/each}
            </ul>
            {/if}
        </section>

        {#if received_gifts === undefined}
            <GiftListSkeleton count={1} />
        {:else if received_gifts.length > 0}
            <section class="collapse collapse-arrow bg-base-100 shadow-sm">
                <input type="checkbox" />
                <h2 class="collapse-title text-lg font-semibold">Déjà reçus ({received_gifts.length})</h2>
                <div class="collapse-content">
                    <ul class="space-y-3">
                        {#each received_gifts as gift (gift.id)}
                            <li class="rounded-box border border-base-300 p-3">
                                <GiftCard {gift}>
                                    {#snippet actions()}
                                        {#if gift.conversation}
                                            <Link href={`/conversations/${gift.conversation.id}`} viewTransition class="btn btn-ghost btn-xs">
                                                Ouvrir la conversation
                                            </Link>
                                        {/if}
                                    {/snippet}
                                </GiftCard>
                            </li>
                        {/each}
                    </ul>
                </div>
            </section>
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
