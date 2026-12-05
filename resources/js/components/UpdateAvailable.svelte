<script lang="ts">
    import { usePage } from '@inertiajs/svelte';
    import type { SharedProps } from '@/types';

    const page = usePage<SharedProps>();
    // Version du build avec lequel la page a été chargée.
    const currentVersion = page.props.app_version;

    let updateAvailable = $state(false);

    async function checkForUpdate() {
        try {
            const response = await fetch('/api/app-version', { cache: 'no-store' });
            if (!response.ok) return;
            const data = (await response.json()) as { app?: unknown };
            if (typeof data.app === 'string' && data.app !== currentVersion) {
                updateAvailable = true;
            }
        } catch {
            // Réseau indisponible : on réessaiera au prochain cycle.
        }
    }

    // $effect ne s'exécute que dans le navigateur (pas en SSR) ; la fonction
    // retournée nettoie le minuteur et le listener à la destruction du composant.
    $effect(() => {
        void checkForUpdate();
        const interval = setInterval(checkForUpdate, 60_000);
        const onVisible = () => {
            if (document.visibilityState === 'visible') void checkForUpdate();
        };
        document.addEventListener('visibilitychange', onVisible);
        return () => {
            clearInterval(interval);
            document.removeEventListener('visibilitychange', onVisible);
        };
    });
</script>

{#if updateAvailable}
    <button
        onclick={() => window.location.reload()}
        class="btn btn-primary btn-sm"
        title="Une nouvelle version de l'application est disponible"
    >
        Mettre à jour
    </button>
{/if}
