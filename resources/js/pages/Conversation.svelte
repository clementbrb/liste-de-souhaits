<script lang="ts">
    import { Link, useForm } from '@inertiajs/svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import GiftCard from '@/components/GiftCard.svelte';
    import { formatDate } from '@/lib/format';
    import type { ChatMessage, Gift } from '@/types';

    interface Props {
        conversation_id: number;
        gift: Gift;
        messages: ChatMessage[];
        is_initiator: boolean;
    }

    let { conversation_id, gift, messages, is_initiator }: Props = $props();

    const form = useForm({ body: '' });

    const backHref = $derived(is_initiator ? `/members/${gift.user_id}` : '/my-gifts');

    function submit(e: SubmitEvent) {
        e.preventDefault();
        form.post(`/conversations/${conversation_id}/messages`, {
            viewTransition: true,
            onSuccess: () => form.reset(),
        });
    }
</script>

<svelte:head>
    <title>Conversation — Liste de Noël</title>
</svelte:head>

<AppLayout>
    <div class="space-y-6">
        <header>
            <Link href={backHref} viewTransition class="btn btn-ghost btn-sm">← Retour</Link>
            <h1 class="mt-2 text-2xl font-bold text-primary">Conversation à propos de « {gift.name} »</h1>
        </header>

        {#if is_initiator}
            <div class="alert alert-info" role="status">
                Cette conversation est anonyme : ne laisse aucun indice qui pourrait révéler qui tu es.
            </div>
        {/if}

        <section class="card bg-base-100 shadow-sm">
            <div class="card-body p-5">
                <GiftCard {gift} />
            </div>
        </section>

        <section class="space-y-3">
            {#each messages as message (message.id)}
                <div class="flex flex-col {message.from_me ? 'items-end' : 'items-start'}">
                    <p class="text-xs text-base-content/50">{message.sender_name} — {formatDate(message.created_at)}</p>
                    <div class="mt-1 max-w-[80%] rounded-box px-4 py-2 {message.from_me ? 'bg-primary text-primary-content' : 'bg-base-300'}">
                        <p class="whitespace-pre-wrap text-sm">{message.body}</p>
                    </div>
                    {#if message.from_me}
                        <span class="badge badge-soft mt-1 {message.status === 'read' ? 'badge-success' : ''}">
                            {message.status === 'read' ? 'Lu' : 'Envoyé'}
                        </span>
                    {/if}
                </div>
            {:else}
                <p class="text-sm text-base-content/50">Aucun message pour l'instant. Lance la conversation ci-dessous.</p>
            {/each}
        </section>

        <form onsubmit={submit} class="card bg-base-100 shadow-sm">
            <div class="card-body p-5">
                <textarea bind:value={form.body} rows="3" class="textarea w-full" placeholder="Ton message..."></textarea>
                {#if form.errors.body}<span class="text-sm text-error">{form.errors.body}</span>{/if}
                <div class="mt-3 flex justify-end">
                    <button type="submit" disabled={form.processing} class="btn btn-primary">Envoyer</button>
                </div>
            </div>
        </form>
    </div>
</AppLayout>
