<script lang="ts">
    import { router, useForm, usePage } from '@inertiajs/svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import ConfirmDialog from '@/components/ConfirmDialog.svelte';
    import type { SharedProps, User } from '@/types';

    interface Props {
        members: User[];
    }

    let { members }: Props = $props();

    const page = usePage<SharedProps>();
    const me = $derived(page.props.auth?.user);

    const form = useForm({ name: '', email: '', is_admin: false });
    let confirm = $state<{ message: string; action: () => void } | null>(null);

    function submit(e: SubmitEvent) {
        e.preventDefault();
        form.post('/admin/members', { viewTransition: true, onSuccess: () => form.reset() });
    }

    function toggleAdmin(member: User) {
        router.post(`/admin/members/${member.id}/role`, {}, { viewTransition: true });
    }

    function askDelete(member: User) {
        confirm = {
            message: `Supprimer ${member.name} et toute sa liste ?`,
            action: () => router.delete(`/admin/members/${member.id}`, { viewTransition: true }),
        };
    }
</script>

<svelte:head>
    <title>Administration — Liste de Noël</title>
</svelte:head>

<AppLayout>
    <div class="space-y-8">
        <header>
            <h1 class="text-2xl font-bold text-primary">Administration</h1>
        </header>

        <section class="card bg-base-100 shadow-sm">
            <div class="card-body p-6">
                <h2 class="card-title">Ajouter un membre</h2>
                <form onsubmit={submit} class="mt-4 space-y-4">
                    <div>
                        <label for="name" class="label">
                            <span class="label-text">Nom</span>
                        </label>
                        <input id="name" type="text" bind:value={form.name} class="input w-full" />
                        {#if form.errors.name}<span class="text-sm text-error">{form.errors.name}</span>{/if}
                    </div>
                    <div>
                        <label for="email" class="label">
                            <span class="label-text">Adresse e-mail (servira à se connecter)</span>
                        </label>
                        <input id="email" type="email" bind:value={form.email} class="input w-full" />
                        {#if form.errors.email}<span class="text-sm text-error">{form.errors.email}</span>{/if}
                    </div>
                    <div class="flex items-center gap-4">
                        <label class="label cursor-pointer gap-2">
                            <input type="checkbox" bind:checked={form.is_admin} class="checkbox checkbox-primary" />
                            <span class="label-text">Admin</span>
                        </label>
                        <button type="submit" disabled={form.processing} class="btn btn-primary">Ajouter</button>
                    </div>
                </form>
            </div>
        </section>

        <section>
            <h2 class="text-lg font-semibold">Membres ({members.length})</h2>
            <ul class="mt-4 space-y-3">
                {#each members as member (member.id)}
                    <li class="card bg-base-100 shadow-sm">
                        <div class="card-body flex-row items-center justify-between p-4">
                            <div>
                                <span class="font-semibold">{member.name}</span>
                                <span class="ml-2 text-sm text-base-content/50">{member.email}</span>
                                {#if member.is_admin}
                                    <span class="badge badge-primary ml-2">Admin</span>
                                {/if}
                            </div>
                            {#if member.id !== me?.id}
                                <div class="flex gap-2 text-xs">
                                    <button onclick={() => toggleAdmin(member)} class="btn btn-ghost btn-xs">
                                        {member.is_admin ? 'Retirer le rôle admin' : 'Rendre admin'}
                                    </button>
                                    <button onclick={() => askDelete(member)} class="btn btn-ghost btn-xs text-error">Supprimer</button>
                                </div>
                            {/if}
                        </div>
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
