<script lang="ts">
    import { usePage } from '@inertiajs/svelte';
    import { startDashboardTour, startMyGiftsTour } from '@/lib/tour';
    import type { SharedProps } from '@/types';

    const page = usePage<SharedProps>();
    const component = $derived(page.component);
    const user = $derived(page.props.auth?.user);

    let startedFor: string | null = null;

    $effect(() => {
        if (!user || user.has_seen_tutorial || startedFor === component) return;
        if (component !== 'Dashboard' && component !== 'MyGifts') return;

        startedFor = component;
        const timer = setTimeout(() => {
            if (component === 'Dashboard') startDashboardTour();
            else startMyGiftsTour();
        }, 500);

        return () => clearTimeout(timer);
    });
</script>
