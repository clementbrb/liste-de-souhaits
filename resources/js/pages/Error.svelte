<script lang="ts">
    import { Link } from '@inertiajs/svelte';

    interface Props {
        error: { status: number; message: string };
    }

    let { error }: Props = $props();
</script>

<svelte:head>
    <title>{error.status} — Liste de Noël</title>
</svelte:head>

<main class="flex min-h-screen flex-col items-center justify-center bg-base-200 px-4 text-center text-base-content">
    <p class="font-serif text-6xl text-primary">{error.status}</p>
    <p class="mt-4 text-lg text-base-content/70">{error.message}</p>
    <Link href="/" viewTransition class="btn btn-primary mt-8">Retour à l'accueil</Link>
</main>
