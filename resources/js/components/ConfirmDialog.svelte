<script lang="ts">
    let { message, onConfirm, onCancel }: { message: string; onConfirm: () => void; onCancel: () => void } = $props();
</script>

<div class="modal modal-open">
    <div class="modal-box">
        <h3 class="text-lg font-bold">Confirmation</h3>
        <p class="py-4 text-sm">{message}</p>
        <div class="modal-action">
            <button onclick={onCancel} class="btn btn-ghost">Annuler</button>
            <button onclick={onConfirm} class="btn btn-primary">Confirmer</button>
        </div>
    </div>
    <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
    <div class="modal-backdrop" role="presentation" onclick={onCancel}></div>
</div>
