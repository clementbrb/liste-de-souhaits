<script lang="ts">
    import { Link, usePage } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import type { SharedProps } from '@/types';

    let { children }: { children: Snippet } = $props();

    const page = usePage<SharedProps>();
    const user = $derived(page.props.auth?.user ?? null);
    const flash = $derived(page.flash ?? {});
</script>

<div class="min-h-screen bg-amber-50 text-stone-800 antialiased">
    <main class="mx-auto max-w-3xl px-4 py-8">
        {#if user}
            <header class="mb-6 flex items-center justify-between">
                <div>
                    <p class="text-sm text-stone-500">Bonjour <span class="font-semibold text-red-700">{user.name}</span></p>
                    <nav class="mt-1 flex gap-3 text-sm">
                        <Link href="/" viewTransition class="text-red-700 hover:underline">Accueil</Link>
                        <Link href="/my-gifts" viewTransition class="text-red-700 hover:underline">Ma liste</Link>
                        {#if user.is_admin}
                            <Link href="/admin/members" viewTransition class="text-red-700 hover:underline">Administration</Link>
                        {/if}
                    </nav>
                </div>
                <Link href="/logout" method="post" viewTransition as="button" class="rounded-lg border border-stone-300 px-3 py-1.5 text-sm text-stone-600 hover:bg-stone-100">
                    Se déconnecter
                </Link>
            </header>
        {/if}

        {#if typeof flash.message === 'string'}
            <div class="mb-4 rounded-lg bg-green-50 p-3 text-sm text-green-800">{flash.message}</div>
        {/if}

        {@render children()}
    </main>
</div>
