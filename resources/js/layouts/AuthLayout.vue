<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

import laravel from '../../images/laravel.svg';
import sky from '../../images/sky.webp';

defineProps<{
    title: string;
    subtitle: string;
}>();
</script>

<template>
    <Head :title="title" />

    <div
        class="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-white px-4 py-12 text-[#706f6c]"
    >
        <div
            class="pointer-events-none absolute inset-0 bg-cover bg-top bg-no-repeat opacity-20"
            :style="{ backgroundImage: `url(${sky})` }"
        />

        <div class="relative z-10 flex w-full max-w-md flex-col items-center gap-6">
            <Link href="/" class="transition opacity-80 hover:opacity-100">
                <img :src="laravel" alt="Laravel" class="h-7 w-auto" />
            </Link>

            <div class="w-full rounded-2xl border border-zinc-200/80 bg-white/85 p-8 shadow-sm backdrop-blur-md">
                <div class="mb-6 flex flex-col gap-1 text-center">
                    <h1 class="text-xl font-semibold tracking-tight text-zinc-900">{{ title }}</h1>
                    <p class="text-sm text-zinc-500">{{ subtitle }}</p>
                </div>

                <slot />
            </div>
        </div>
    </div>
</template>
