<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

import type { PaginationLink } from '../types';

defineProps<{
    links: PaginationLink[];
    from: number | null;
    to: number | null;
    total: number;
    lastPage: number;
}>();

function formatLabel(label: string): string {
    return label
        .replace(/&laquo;/g, '«')
        .replace(/&raquo;/g, '»')
        .replace(/&hellip;/g, '…');
}
</script>

<template>
    <div
        v-if="total > 0"
        class="flex flex-col items-center justify-between gap-3 border-t border-zinc-200/80 bg-zinc-50/50 px-5 py-3.5 sm:flex-row"
    >
        <p class="text-xs text-zinc-500">
            Showing
            <span class="font-medium text-zinc-900">{{ from ?? 0 }}</span>
            to
            <span class="font-medium text-zinc-900">{{ to ?? 0 }}</span>
            of
            <span class="font-medium text-zinc-900">{{ total }}</span>
            results
        </p>

        <nav v-if="lastPage > 1" aria-label="Pagination" class="flex flex-wrap items-center gap-1">
            <template v-for="(link, index) in links" :key="index">
                <Link
                    v-if="link.url"
                    :href="link.url"
                    preserve-scroll
                    :class="[
                        'inline-flex min-w-8 items-center justify-center rounded-lg px-2.5 py-1.5 text-xs font-medium transition',
                        link.active
                            ? 'bg-zinc-900 text-white shadow-xs'
                            : 'border border-zinc-200 bg-white text-zinc-700 hover:bg-zinc-100',
                    ]"
                >
                    {{ formatLabel(link.label) }}
                </Link>
                <span
                    v-else
                    class="inline-flex min-w-8 items-center justify-center rounded-lg border border-zinc-200/70 bg-zinc-50 px-2.5 py-1.5 text-xs text-zinc-400"
                >
                    {{ formatLabel(link.label) }}
                </span>
            </template>
        </nav>
    </div>
</template>
