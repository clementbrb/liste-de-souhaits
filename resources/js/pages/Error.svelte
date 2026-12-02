<script lang="ts">
    interface Props {
        error: { status: number; message: string };
    }

    let { error }: Props = $props();
</script>

<svelte:head>
    <title>{error.status} — Liste de Noël</title>
</svelte:head>

<main class="mx-auto max-w-3xl px-4 py-16 text-center">
    <p class="font-serif text-6xl text-red-700">{error.status}</p>
    <p class="mt-4 text-lg text-stone-600">{error.message}</p>
    <a href="/" class="mt-8 inline-block rounded-lg bg-red-700 px-4 py-2 text-white hover:bg-red-800">
        Retour à l'accueil
    </a>
</main>
