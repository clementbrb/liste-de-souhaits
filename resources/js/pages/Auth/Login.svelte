<script lang="ts">
    import { useForm, usePage } from '@inertiajs/svelte';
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

<div class="mx-auto mt-16 max-w-md rounded-2xl bg-white p-8 shadow">
    <h1 class="text-2xl font-bold text-red-700">Liste de Noël familiale</h1>
    <p class="mt-2 text-sm text-stone-500">
        Entre ton adresse e-mail : tu recevras un lien de connexion, aucun mot de passe requis.
    </p>

    {#if linkSent}
        <div class="mt-6 rounded-lg bg-green-50 p-4 text-sm text-green-800">
            Si cette adresse est celle d'un membre de la famille, un e-mail avec un lien de connexion vient d'être envoyé.
            Pense à vérifier tes spams.
        </div>
    {:else}
        <form onsubmit={submit} class="mt-6 space-y-4">
            <div>
                <label for="email" class="block text-sm font-medium">Adresse e-mail</label>
                <input
                    id="email"
                    type="email"
                    bind:value={form.email}
                    required
                    class="mt-1 w-full rounded-lg border-stone-300 shadow-sm focus:border-red-500 focus:ring-red-500"
                />
                {#if form.errors.email}
                    <span class="text-sm text-red-600">{form.errors.email}</span>
                {/if}
            </div>
            <button
                type="submit"
                disabled={form.processing}
                class="w-full rounded-lg bg-red-700 px-4 py-2 font-semibold text-white hover:bg-red-800 disabled:opacity-60"
            >
                Recevoir mon lien de connexion
            </button>
        </form>
    {/if}
</div>
