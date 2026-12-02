import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/svelte';
import { fireConfetti } from '@/lib/confetti';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

if (typeof window !== 'undefined') {
    window.addEventListener('confetti', fireConfetti);
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
