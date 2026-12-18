<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { onMounted, ref, watch } from 'vue';

import AppSidebar from '../components/AppSidebar.vue';
import type { BreadcrumbItem } from '../types';

withDefaults(
    defineProps<{
        breadcrumbs?: BreadcrumbItem[];
    }>(),
    {
        breadcrumbs: () => [],
    },
);

const SIDEBAR_STORAGE_KEY = 'sidebar_collapsed';

const sidebarOpen = ref(false);
const sidebarCollapsed = ref(false);

onMounted(() => {
    sidebarCollapsed.value = localStorage.getItem(SIDEBAR_STORAGE_KEY) === 'true';
});

watch(sidebarCollapsed, (collapsed) => {
    if (typeof window !== 'undefined') {
        localStorage.setItem(SIDEBAR_STORAGE_KEY, String(collapsed));
    }
});
</script>

<template>
    <div class="flex min-h-screen bg-white text-zinc-900">
        <AppSidebar :open="sidebarOpen" :collapsed="sidebarCollapsed" @close="sidebarOpen = false" />

        <div class="flex min-w-0 flex-1 flex-col">
            <header
                class="flex h-14 shrink-0 items-center gap-3 border-b border-zinc-200/80 bg-white/90 px-4 backdrop-blur-sm lg:px-6"
            >
                <button
                    type="button"
                    class="rounded-md p-1.5 text-zinc-500 hover:bg-zinc-100 hover:text-zinc-900 lg:hidden"
                    aria-label="Open sidebar"
                    @click="sidebarOpen = true"
                >
                    <svg class="size-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
                        <path
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            d="M3.75 6.75h16.5M3.75 12h16.5m-16.5 5.25h16.5"
                        />
                    </svg>
                </button>

                <button
                    type="button"
                    class="hidden cursor-pointer rounded-md p-1.5 text-zinc-500 transition hover:bg-zinc-100 hover:text-zinc-900 lg:inline-flex"
                    :aria-label="sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'"
                    :title="sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'"
                    @click="sidebarCollapsed = !sidebarCollapsed"
                >
                    <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
                        <rect x="3" y="4" width="18" height="16" rx="2" />
                        <path stroke-linecap="round" stroke-linejoin="round" d="M9 4v16" />
                    </svg>
                </button>

                <nav v-if="breadcrumbs.length > 0" aria-label="Breadcrumb" class="flex items-center gap-2 text-sm">
                    <template v-for="(item, index) in breadcrumbs" :key="item.title">
                        <span v-if="index > 0" class="text-zinc-300">/</span>
                        <Link
                            v-if="item.href && index < breadcrumbs.length - 1"
                            :href="item.href"
                            class="text-zinc-500 transition hover:text-zinc-900"
                        >
                            {{ item.title }}
                        </Link>
                        <span v-else class="font-medium text-zinc-900">{{ item.title }}</span>
                    </template>
                </nav>

                <div v-if="$slots['header-actions']" class="ml-auto flex items-center gap-2">
                    <slot name="header-actions" />
                </div>
            </header>

            <main class="flex-1 p-4 lg:p-6">
                <slot />
            </main>
        </div>
    </div>
</template>
