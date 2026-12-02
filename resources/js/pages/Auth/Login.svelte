<script lang="ts">
    import { useForm, usePage } from '@inertiajs/svelte';
    import ThemeSwitcher from '@/components/ThemeSwitcher.svelte';
    import type { SharedProps } from '@/types';

    const form = useForm({ email: '' });
    const page = usePage<SharedProps>();
    const linkSent = $derived(page.flash?.link_sent === true);

    function submit(e: SubmitEvent) {
        e.preventDefault();
        form.post('/login', { viewTransition: true });
    }
</script>

<svelte:head>
    <title>Connexion — Liste de Noël</title>
</svelte:head>

<div class="flex min-h-screen items-center justify-center bg-base-200 px-4 text-base-content antialiased">
    <div class="absolute right-4 top-4">
        <ThemeSwitcher />
    </div>
    <div class="card w-full max-w-md bg-base-100 shadow-xl">
        <div class="card-body p-8">
            <h1 class="card-title text-primary">Liste de Noël familiale</h1>
            <p class="mt-2 text-sm text-base-content/60">
                Entre ton adresse e-mail : tu recevras un lien de connexion, aucun mot de passe requis.
            </p>

            {#if linkSent}
                <div class="alert alert-success mt-6" role="status">
                    <span>
                        Si cette adresse est celle d'un membre de la famille, un e-mail avec un lien de connexion vient d'être envoyé.
                        Pense à vérifier tes spams.
                    </span>
                </div>
            {:else}
                <form onsubmit={submit} class="mt-6 space-y-4">
                    <div>
                        <label for="email" class="label">
                            <span class="label-text">Adresse e-mail</span>
                        </label>
                        <input id="email" type="email" bind:value={form.email} required class="input w-full" />
                        {#if form.errors.email}
                            <span class="text-sm text-error">{form.errors.email}</span>
                        {/if}
                    </div>
                    <button type="submit" disabled={form.processing} class="btn btn-primary w-full">
                        Recevoir mon lien de connexion
                    </button>
                </form>
            {/if}
        </div>
    </div>
</div>
