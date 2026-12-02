<script lang="ts">
    let { message, onConfirm, onCancel }: { message: string; onConfirm: () => void; onCancel: () => void } = $props();
</script>

<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<div class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4" role="presentation" onclick={onCancel}>
    <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions a11y_interactive_supports_focus -->
    <div
        class="w-full max-w-sm rounded-2xl bg-white p-6 shadow-xl"
        role="dialog"
        aria-modal="true"
        tabindex="-1"
        onclick={(e) => e.stopPropagation()}
    >
        <h3 class="text-lg font-semibold text-stone-800">Confirmation</h3>
        <p class="mt-2 text-sm text-stone-600">{message}</p>
        <div class="mt-5 flex justify-end gap-3">
            <button onclick={onCancel} class="rounded-lg border border-stone-300 px-4 py-2 text-sm text-stone-600 hover:bg-stone-100">
                Annuler
            </button>
            <button onclick={onConfirm} class="rounded-lg bg-red-700 px-4 py-2 text-sm font-semibold text-white hover:bg-red-800">
                Confirmer
            </button>
        </div>
    </div>
</div>
