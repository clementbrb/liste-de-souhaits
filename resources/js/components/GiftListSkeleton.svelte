<script lang="ts">
    let { count = 3 }: { count?: number } = $props();
</script>

<ul class="space-y-4" aria-busy="true" aria-label="Chargement des souhaits…">
    {#each Array.from({ length: count }) as _, i (i)}
        <li class="card bg-base-100 shadow-sm">
            <div class="card-body p-5">
                <div class="flex items-start justify-between gap-4">
                    <div class="flex-1 space-y-2">
                        <div class="skeleton h-5 w-2/3"></div>
                        <div class="skeleton h-3 w-1/4"></div>
                        <div class="skeleton h-4 w-full"></div>
                        <div class="flex flex-wrap gap-2 pt-1">
                            <div class="skeleton h-6 w-24 rounded-full"></div>
                            <div class="skeleton h-6 w-16 rounded-full"></div>
                            <div class="skeleton h-6 w-20 rounded-full"></div>
                        </div>
                    </div>
                    <div class="flex shrink-0 flex-col items-end gap-2">
                        <div class="skeleton h-7 w-20"></div>
                        <div class="skeleton h-7 w-28"></div>
                    </div>
                </div>
            </div>
        </li>
    {/each}
</ul>
