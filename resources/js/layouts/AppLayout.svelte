<script lang="ts">
    import {Link, usePage} from '@inertiajs/svelte';
    import type {Snippet} from 'svelte';
    import AppTour from '@/components/AppTour.svelte';
    import ThemeSwitcher from '@/components/ThemeSwitcher.svelte';
    import UpdateAvailable from '@/components/UpdateAvailable.svelte';
    import { replayTour } from '@/lib/tour';
    import type {SharedProps} from '@/types';

    let {children}: { children: Snippet } = $props();

    const page = usePage<SharedProps>();
    const component = $derived(page.component);
    const name = $derived(page.props.name);
    const subtitle = $derived(page.props.subtitle);
    const user = $derived(page.props.auth?.user ?? null);
    const flash = $derived(page.flash ?? {});
</script>

<div class="min-h-screen bg-base-200 text-base-content antialiased">
    <main class="mx-auto max-w-3xl px-4 py-8">
        {#if user}
            <header class="sticky top-0 z-10 -mx-4 mb-6 space-y-2 bg-base-200 px-4 py-4">
                <div class="flex items-start justify-between gap-4">
                    <div class="flex items-center gap-2">
                        <img src="/favicon.svg" alt="" class="size-7" />
                        <div>
                            <p class="text-xl font-bold text-primary">{name}</p>
                            {#if subtitle}
                                <p class="text-sm font-semibold text-primary/80">{subtitle}</p>
                            {/if}
                        </div>
                    </div>
                    <div class="flex flex-col items-end gap-2">
                        <div class="flex items-center gap-2">
                            <UpdateAvailable />
                            <ThemeSwitcher/>
                            <Link href="/logout" method="post" viewTransition as="button" class="btn btn-outline btn-sm">
                                Se déconnecter
                            </Link>
                        </div>
                        <p class="text-sm text-base-content/60">
                            Connecté en tant que <span class="font-semibold text-primary">{user.name}</span>
                        </p>
                    </div>
                </div>
                <nav class="flex gap-1 text-sm">
                    <Link href="/" viewTransition class="btn btn-ghost btn-sm">Accueil</Link>
                    <Link href="/my-gifts" id="tour-nav-my-list" viewTransition class="btn btn-ghost btn-sm">Ma liste</Link>
                    <button onclick={() => replayTour(component)} class="btn btn-ghost btn-sm">
                        Revoir le tutoriel de l'app
                    </button>
                    {#if user.is_admin}
                        <Link href="/admin/members" viewTransition class="btn btn-ghost btn-sm">Administration
                        </Link>
                    {/if}
                </nav>
            </header>
        {/if}

        {#if typeof flash.message === 'string'}
            <div class="alert alert-success mb-4" role="status">{flash.message}</div>
        {/if}

        {@render children()}
    </main>

    <AppTour />
</div>
