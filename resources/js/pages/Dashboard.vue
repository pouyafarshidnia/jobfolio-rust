<script setup lang="ts">
import { Head, router } from '@inertiajs/vue3';
import { computed } from 'vue';

import AppLayout from '../layouts/AppLayout.vue';
import type { BreadcrumbItem, User } from '../types';

interface DashboardStats {
    pending: number;
    processing: number;
    rejected: number;
    today: number;
}

interface MonthlyCount {
    month: number;
    total: number;
}

const props = defineProps<{
    user: User;
    stats: DashboardStats;
    monthly: MonthlyCount[];
    year: number;
}>();

const breadcrumbs: BreadcrumbItem[] = [
    {
        title: 'Dashboard',
        href: '/dashboard',
    },
];

const monthLabels = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

const currentYear = new Date().getFullYear();
const yearOptions = Array.from({ length: 5 }, (_, i) => currentYear - i);

const maxMonthlyTotal = computed(() => Math.max(1, ...props.monthly.map((m) => m.total)));

function onYearChange(event: Event) {
    const selected = (event.target as HTMLSelectElement).value;
    router.get('/dashboard', { year: selected }, { preserveState: true, preserveScroll: true });
}
</script>

<template>
    <Head title="Dashboard" />

    <AppLayout :breadcrumbs="breadcrumbs">
        <div class="flex flex-col gap-6">
            <div>
                <h1 class="text-lg font-semibold text-zinc-900">Application Overview</h1>
                <p class="mt-0.5 text-sm text-zinc-500">Summary of your tracked job applications.</p>
            </div>

            <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <div class="relative overflow-hidden rounded-xl border border-amber-200/80 bg-white p-5 shadow-xs">
                    <div class="flex items-start justify-between">
                        <div>
                            <p class="text-sm font-medium text-zinc-500">Pending</p>
                            <p class="mt-1.5 text-3xl font-bold text-zinc-900">{{ stats.pending }}</p>
                            <p class="mt-1 text-xs text-zinc-400">Awaiting review</p>
                        </div>
                        <span class="flex size-10 items-center justify-center rounded-lg bg-amber-50 text-amber-600">
                            <svg
                                class="size-5"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="1.8"
                            >
                                <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="M12 6v6h4.5m4.5 0a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z"
                                />
                            </svg>
                        </span>
                    </div>
                    <div class="absolute inset-x-0 bottom-0 h-1 bg-amber-500" />
                </div>

                <div class="relative overflow-hidden rounded-xl border border-blue-200/80 bg-white p-5 shadow-xs">
                    <div class="flex items-start justify-between">
                        <div>
                            <p class="text-sm font-medium text-zinc-500">Processing</p>
                            <p class="mt-1.5 text-3xl font-bold text-zinc-900">{{ stats.processing }}</p>
                            <p class="mt-1 text-xs text-zinc-400">Under evaluation</p>
                        </div>
                        <span class="flex size-10 items-center justify-center rounded-lg bg-blue-50 text-blue-600">
                            <svg
                                class="size-5"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="1.8"
                            >
                                <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99"
                                />
                            </svg>
                        </span>
                    </div>
                    <div class="absolute inset-x-0 bottom-0 h-1 bg-blue-500" />
                </div>

                <div class="relative overflow-hidden rounded-xl border border-red-200/80 bg-white p-5 shadow-xs">
                    <div class="flex items-start justify-between">
                        <div>
                            <p class="text-sm font-medium text-zinc-500">Rejected</p>
                            <p class="mt-1.5 text-3xl font-bold text-zinc-900">{{ stats.rejected }}</p>
                            <p class="mt-1 text-xs text-zinc-400">Not accepted</p>
                        </div>
                        <span class="flex size-10 items-center justify-center rounded-lg bg-red-50 text-red-600">
                            <svg
                                class="size-5"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="1.8"
                            >
                                <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="m9.75 9.75 4.5 4.5m0-4.5-4.5 4.5M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z"
                                />
                            </svg>
                        </span>
                    </div>
                    <div class="absolute inset-x-0 bottom-0 h-1 bg-red-500" />
                </div>

                <div class="relative overflow-hidden rounded-xl border border-emerald-200/80 bg-white p-5 shadow-xs">
                    <div class="flex items-start justify-between">
                        <div>
                            <p class="text-sm font-medium text-zinc-500">Applied Today</p>
                            <p class="mt-1.5 text-3xl font-bold text-zinc-900">{{ stats.today }}</p>
                            <p class="mt-1 text-xs text-zinc-400">Submitted today</p>
                        </div>
                        <span
                            class="flex size-10 items-center justify-center rounded-lg bg-emerald-50 text-emerald-600"
                        >
                            <svg
                                class="size-5"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="1.8"
                            >
                                <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="M6.75 3v2.25M17.25 3v2.25M3 18.75V7.5a2.25 2.25 0 0 1 2.25-2.25h13.5A2.25 2.25 0 0 1 21 7.5v11.25m-18 0A2.25 2.25 0 0 0 5.25 21h13.5A2.25 2.25 0 0 0 21 18.75m-18 0v-7.5A2.25 2.25 0 0 1 5.25 9h13.5A2.25 2.25 0 0 1 21 11.25v7.5"
                                />
                            </svg>
                        </span>
                    </div>
                    <div class="absolute inset-x-0 bottom-0 h-1 bg-emerald-500" />
                </div>
            </div>

            <div class="rounded-xl border border-zinc-200/80 bg-white p-6 shadow-xs">
                <div class="mb-6 flex items-center justify-between gap-4">
                    <h2 class="text-sm font-semibold text-zinc-800">Applications by Month</h2>
                    <select
                        :value="year"
                        aria-label="Filter year"
                        class="rounded-lg border border-zinc-200 bg-white px-3 py-1.5 text-sm text-zinc-900 focus:border-[#F53003] focus:outline-none focus:ring-2 focus:ring-[#F53003]/15"
                        @change="onYearChange"
                    >
                        <option v-for="y in yearOptions" :key="y" :value="y">{{ y }}</option>
                    </select>
                </div>

                <div class="grid h-52 grid-cols-12 items-end gap-2 sm:gap-3">
                    <div
                        v-for="item in monthly"
                        :key="item.month"
                        class="flex h-full flex-col items-center justify-end gap-2"
                    >
                        <span class="text-[11px] font-medium text-zinc-500">{{ item.total }}</span>
                        <div class="flex w-full flex-1 items-end">
                            <div
                                class="w-full rounded-t-md bg-zinc-900/85 transition-all"
                                :style="{
                                    height: `${Math.max(item.total > 0 ? 8 : 2, Math.round((item.total / maxMonthlyTotal) * 100))}%`,
                                }"
                            />
                        </div>
                        <span class="text-xs text-zinc-500">{{ monthLabels[item.month - 1] }}</span>
                    </div>
                </div>
            </div>
        </div>
    </AppLayout>
</template>
