<script lang="ts">
    import { router, useForm } from '@inertiajs/svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import GiftCard from '@/components/GiftCard.svelte';
    import type { Gift } from '@/types';

    interface Props {
        gifts: Gift[];
    }

    let { gifts }: Props = $props();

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
            message: 'Supprimer ce cadeau ?',
            action: () => router.delete(`/gifts/${gift.id}`, { viewTransition: true }),
        };
    }

    function askReceived(gift: Gift) {
        confirm = {
            message: 'Confirmer que tu as bien reçu ce cadeau ?',
            action: () => router.post(`/gifts/${gift.id}/received`, {}, { viewTransition: true, onSuccess: () => window.dispatchEvent(new Event('confetti')) }),
        };
    }
</script>

<svelte:head>
    <title>Ma liste — Liste de Noël</title>
</svelte:head>

<AppLayout>
    <div class="space-y-8">
        <header class="flex items-center justify-between">
            <h1 class="text-2xl font-bold text-red-700">Ma liste de cadeaux</h1>
        </header>

        <section class="rounded-2xl bg-white p-6 shadow">
            <h2 class="text-lg font-semibold">{editingId ? 'Modifier le cadeau' : 'Ajouter un cadeau'}</h2>
            <form onsubmit={submit} class="mt-4 space-y-4">
                <div>
                    <label for="name" class="block text-sm font-medium">Nom / courte description *</label>
                    <input
                        id="name"
                        type="text"
                        bind:value={form.name}
                        class="mt-1 w-full rounded-lg border-stone-300 shadow-sm focus:border-red-500 focus:ring-red-500"
                    />
                    {#if form.errors.name}<span class="text-sm text-red-600">{form.errors.name}</span>{/if}
                </div>
                <div>
                    <label for="description" class="block text-sm font-medium">Description complémentaire (couleur, taille, quantité...)</label>
                    <textarea
                        id="description"
                        rows="2"
                        bind:value={form.description}
                        class="mt-1 w-full rounded-lg border-stone-300 shadow-sm focus:border-red-500 focus:ring-red-500"
                    ></textarea>
                    {#if form.errors.description}<span class="text-sm text-red-600">{form.errors.description}</span>{/if}
                </div>
                <div class="grid gap-4 sm:grid-cols-2">
                    <div>
                        <label for="url" class="block text-sm font-medium">Lien URL</label>
                        <input
                            id="url"
                            type="url"
                            bind:value={form.url}
                            placeholder="https://..."
                            class="mt-1 w-full rounded-lg border-stone-300 shadow-sm focus:border-red-500 focus:ring-red-500"
                        />
                        {#if form.errors.url}<span class="text-sm text-red-600">{form.errors.url}</span>{/if}
                    </div>
                    <div>
                        <label for="price" class="block text-sm font-medium">Prix ou fourchette de prix</label>
                        <input
                            id="price"
                            type="text"
                            bind:value={form.price}
                            placeholder="ex : 20-30 €"
                            class="mt-1 w-full rounded-lg border-stone-300 shadow-sm focus:border-red-500 focus:ring-red-500"
                        />
                        {#if form.errors.price}<span class="text-sm text-red-600">{form.errors.price}</span>{/if}
                    </div>
                </div>
                <div class="grid gap-4 sm:grid-cols-2">
                    <div>
                        <label for="condition" class="block text-sm font-medium">Neuf ou d'occasion</label>
                        <select
                            id="condition"
                            bind:value={form.condition}
                            class="mt-1 w-full rounded-lg border-stone-300 shadow-sm focus:border-red-500 focus:ring-red-500"
                        >
                            <option value="">Peu importe</option>
                            <option value="neuf">Neuf</option>
                            <option value="occasion">Occasion</option>
                        </select>
                        {#if form.errors.condition}<span class="text-sm text-red-600">{form.errors.condition}</span>{/if}
                    </div>
                    <div>
                        <label for="desire_level" class="block text-sm font-medium">Niveau d'envie * (1 à 5)</label>
                        <select
                            id="desire_level"
                            bind:value={form.desire_level}
                            class="mt-1 w-full rounded-lg border-stone-300 shadow-sm focus:border-red-500 focus:ring-red-500"
                        >
                            {#each [1, 2, 3, 4, 5] as level (level)}
                                <option value={level}>{level} / 5</option>
                            {/each}
                        </select>
                        {#if form.errors.desire_level}<span class="text-sm text-red-600">{form.errors.desire_level}</span>{/if}
                    </div>
                </div>
                <div class="flex gap-3">
                    <button
                        type="submit"
                        disabled={form.processing}
                        class="rounded-lg bg-red-700 px-4 py-2 text-sm font-semibold text-white hover:bg-red-800 disabled:opacity-60"
                    >
                        {editingId ? 'Enregistrer' : 'Ajouter'}
                    </button>
                    {#if editingId}
                        <button type="button" onclick={cancelEdit} class="rounded-lg border border-stone-300 px-4 py-2 text-sm hover:bg-stone-100">
                            Annuler
                        </button>
                    {/if}
                </div>
            </form>
        </section>

        <section>
            <h2 class="text-lg font-semibold">Mes idées ({gifts.length})</h2>
            <ul class="mt-4 space-y-4">
                {#each gifts as gift (gift.id)}
                    <li class="rounded-2xl bg-white p-5 shadow">
                        <GiftCard {gift}>
                            {#snippet actions()}
                                <div class="flex shrink-0 flex-col items-end gap-2">
                                    <div class="flex gap-2">
                                        <button onclick={() => edit(gift)} class="text-xs text-stone-500 hover:text-red-700">Modifier</button>
                                        <button onclick={() => askDelete(gift)} class="text-xs text-red-600 hover:underline">Supprimer</button>
                                    </div>
                                    <button
                                        onclick={() => askReceived(gift)}
                                        class="rounded-lg bg-green-700 px-3 py-1.5 text-xs font-semibold text-white hover:bg-green-800"
                                    >
                                        Reçu, merci !
                                    </button>
                                </div>
                            {/snippet}
                        </GiftCard>
                    </li>
                {:else}
                    <li class="rounded-2xl bg-white p-5 text-sm text-stone-500 shadow">
                        Aucune idée pour l'instant. Ajoute ton premier cadeau ci-dessus.
                    </li>
                {/each}
            </ul>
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
