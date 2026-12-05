<script setup lang="ts">
import { Head } from '@inertiajs/vue3';

import AppLayout from '../layouts/AppLayout.vue';
import type { BreadcrumbItem, User } from '../types';

defineProps<{
    user: User;
}>();

const breadcrumbs: BreadcrumbItem[] = [
    {
        title: 'Dashboard',
        href: '/dashboard',
    },
];
</script>

<template>
    <Head title="Dashboard" />

    <AppLayout :breadcrumbs="breadcrumbs">
        <div class="flex h-full flex-1 flex-col gap-4">
            <div class="grid auto-rows-min gap-4 md:grid-cols-3">
                <div
                    class="relative aspect-video overflow-hidden rounded-xl border border-zinc-200/80 bg-zinc-50/60 p-5"
                >
                    <p class="text-xs font-medium uppercase tracking-wider text-zinc-400">Account</p>
                    <p class="mt-2 text-lg font-semibold text-zinc-900">{{ user.name }}</p>
                    <p class="text-sm text-zinc-500">{{ user.email }}</p>
                </div>

                <div
                    class="relative aspect-video overflow-hidden rounded-xl border border-zinc-200/80 bg-zinc-50/60 p-5"
                >
                    <p class="text-xs font-medium uppercase tracking-wider text-zinc-400">Status</p>
                    <p class="mt-2 text-lg font-semibold text-zinc-900">Authenticated</p>
                    <p class="text-sm text-zinc-500">Session active</p>
                </div>

                <div
                    class="relative aspect-video overflow-hidden rounded-xl border border-zinc-200/80 bg-zinc-50/60 p-5"
                >
                    <p class="text-xs font-medium uppercase tracking-wider text-zinc-400">Framework</p>
                    <p class="mt-2 text-lg font-semibold text-zinc-900">Laravel for Rust</p>
                    <p class="text-sm text-zinc-500">Inertia + Vue 3</p>
                </div>
            </div>

            <div class="relative min-h-[50vh] flex-1 rounded-xl border border-zinc-200/80 bg-zinc-50/40 p-6">
                <h2 class="text-base font-semibold text-zinc-900">Welcome to your Dashboard</h2>
                <p class="mt-1 text-sm text-zinc-500">You are signed in and ready to build your application.</p>
            </div>
        </div>
    </AppLayout>
</template>
