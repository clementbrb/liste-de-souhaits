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
        <header class="flex items-center justify-between">
            <h1 class="text-2xl font-bold text-red-700">Administration</h1>
        </header>

        <section class="rounded-2xl bg-white p-6 shadow">
            <h2 class="text-lg font-semibold">Ajouter un membre</h2>
            <form onsubmit={submit} class="mt-4 space-y-4">
                <div>
                    <label for="name" class="block text-sm font-medium">Nom</label>
                    <input
                        id="name"
                        type="text"
                        bind:value={form.name}
                        class="mt-1 w-full rounded-lg border-stone-300 shadow-sm focus:border-red-500 focus:ring-red-500"
                    />
                    {#if form.errors.name}<span class="text-sm text-red-600">{form.errors.name}</span>{/if}
                </div>
                <div>
                    <label for="email" class="block text-sm font-medium">Adresse e-mail (servira à se connecter)</label>
                    <input
                        id="email"
                        type="email"
                        bind:value={form.email}
                        class="mt-1 w-full rounded-lg border-stone-300 shadow-sm focus:border-red-500 focus:ring-red-500"
                    />
                    {#if form.errors.email}<span class="text-sm text-red-600">{form.errors.email}</span>{/if}
                </div>
                <div class="flex items-center gap-4">
                    <label class="flex items-center gap-2 text-sm">
                        <input type="checkbox" bind:checked={form.is_admin} class="rounded border-stone-300 text-red-700 focus:ring-red-500" />
                        Admin
                    </label>
                    <button
                        type="submit"
                        disabled={form.processing}
                        class="rounded-lg bg-red-700 px-4 py-2 text-sm font-semibold text-white hover:bg-red-800 disabled:opacity-60"
                    >
                        Ajouter
                    </button>
                </div>
            </form>
        </section>

        <section>
            <h2 class="text-lg font-semibold">Membres ({members.length})</h2>
            <ul class="mt-4 space-y-3">
                {#each members as member (member.id)}
                    <li class="flex items-center justify-between rounded-2xl bg-white p-4 shadow">
                        <div>
                            <span class="font-semibold">{member.name}</span>
                            <span class="ml-2 text-sm text-stone-500">{member.email}</span>
                            {#if member.is_admin}
                                <span class="ml-2 rounded-full bg-red-100 px-2 py-0.5 text-xs font-medium text-red-800">Admin</span>
                            {/if}
                        </div>
                        {#if member.id !== me?.id}
                            <div class="flex gap-3 text-xs">
                                <button onclick={() => toggleAdmin(member)} class="text-stone-500 hover:text-red-700">
                                    {member.is_admin ? 'Retirer le rôle admin' : 'Rendre admin'}
                                </button>
                                <button onclick={() => askDelete(member)} class="text-red-600 hover:underline">Supprimer</button>
                            </div>
                        {/if}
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
