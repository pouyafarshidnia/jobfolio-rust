<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import laravel from '../../images/laravel.svg';
import type { NavItem, SharedProps } from '../types';

withDefaults(
    defineProps<{
        open: boolean;
        collapsed?: boolean;
    }>(),
    {
        collapsed: false,
    },
);

const emit = defineEmits<{
    close: [];
}>();

const page = usePage<SharedProps>();
const appName = computed(() => page.props.name || 'Laravel');
const user = computed(() => page.props.auth?.user ?? null);

const mainNavItems: NavItem[] = [
    {
        title: 'Dashboard',
        href: '/dashboard',
    },
    {
        title: 'Countries',
        href: '/countries',
    },
    {
        title: 'Applications',
        href: '/applications',
    },
];

const userInitials = computed(() => {
    const name = user.value?.name?.trim();
    if (!name) return '?';
    return name
        .split(/\s+/)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase() ?? '')
        .join('');
});

function isActive(href: string): boolean {
    return page.url === href || page.url.startsWith(`${href}/`);
}
</script>

<template>
    <div v-if="open" class="fixed inset-0 z-30 bg-zinc-950/30 backdrop-blur-[1px] lg:hidden" @click="emit('close')" />

    <aside
        :class="[
            'fixed inset-y-0 left-0 z-40 flex shrink-0 flex-col border-r border-zinc-200 bg-zinc-50/95 backdrop-blur-md transition-all duration-200 lg:static lg:translate-x-0',
            open ? 'translate-x-0' : '-translate-x-full',
            collapsed ? 'w-64 lg:w-16' : 'w-64',
        ]"
    >
        <div
            :class="[
                'flex h-14 items-center border-b border-zinc-200/80',
                collapsed ? 'justify-between px-4 lg:justify-center lg:px-2' : 'justify-between px-4',
            ]"
        >
            <Link
                href="/dashboard"
                :title="appName"
                class="flex items-center gap-2.5 text-sm font-semibold text-zinc-900"
                @click="emit('close')"
            >
                <span class="flex size-8 shrink-0 items-center justify-center rounded-lg bg-zinc-900 p-1.5">
                    <img :src="laravel" alt="Laravel" class="size-full brightness-0 invert" />
                </span>
                <span :class="['truncate', collapsed ? 'lg:hidden' : '']">{{ appName }}</span>
            </Link>

            <button
                type="button"
                class="rounded-md p-1.5 text-zinc-500 hover:bg-zinc-200/60 hover:text-zinc-900 lg:hidden"
                aria-label="Close sidebar"
                @click="emit('close')"
            >
                <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path stroke-linecap="round" stroke-linejoin="round" d="M6 18 18 6M6 6l12 12" />
                </svg>
            </button>
        </div>

        <nav class="flex-1 overflow-y-auto px-3 py-4">
            <p
                :class="[
                    'px-2.5 pb-2 text-[11px] font-medium uppercase tracking-wider text-zinc-400',
                    collapsed ? 'lg:hidden' : '',
                ]"
            >
                Platform
            </p>
            <ul class="flex flex-col gap-1">
                <li v-for="item in mainNavItems" :key="item.href">
                    <Link
                        :href="item.href"
                        :title="collapsed ? item.title : undefined"
                        :class="[
                            'flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-sm font-medium transition',
                            collapsed ? 'lg:justify-center lg:px-2' : '',
                            isActive(item.href)
                                ? 'bg-zinc-900 text-white shadow-xs'
                                : 'text-zinc-600 hover:bg-zinc-200/70 hover:text-zinc-900',
                        ]"
                        @click="emit('close')"
                    >
                        <svg
                            v-if="item.href === '/dashboard'"
                            class="size-4 shrink-0"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.8"
                        >
                            <rect x="3" y="3" width="7" height="9" rx="1.5" />
                            <rect x="14" y="3" width="7" height="5" rx="1.5" />
                            <rect x="14" y="12" width="7" height="9" rx="1.5" />
                            <rect x="3" y="16" width="7" height="5" rx="1.5" />
                        </svg>
                        <svg
                            v-else-if="item.href === '/countries'"
                            class="size-4 shrink-0"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.8"
                        >
                            <circle cx="12" cy="12" r="9" />
                            <path
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                d="M3.6 9h16.8M3.6 15h16.8M12 3a14.5 14.5 0 0 0 0 18M12 3a14.5 14.5 0 0 1 0 18"
                            />
                        </svg>
                        <svg
                            v-else
                            class="size-4 shrink-0"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.8"
                        >
                            <path
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                d="M20.25 14.15v4.25c0 1.094-.787 2.036-1.872 2.18-2.087.277-4.216.42-6.378.42s-4.291-.143-6.378-.42c-1.085-.144-1.872-1.086-1.872-2.18v-4.25m16.5 0a2.18 2.18 0 0 0 .75-1.661V8.706c0-1.081-.768-2.015-1.837-2.175a48.114 48.114 0 0 0-3.413-.387m4.5 8.006c-.194.165-.42.295-.673.38A23.978 23.978 0 0 1 12 15.75c-2.648 0-5.195-.429-7.577-1.22a2.016 2.016 0 0 1-.673-.38m0 0A2.18 2.18 0 0 1 3 12.489V8.706c0-1.081.768-2.015 1.837-2.175a48.111 48.111 0 0 1 3.413-.387m7.5 0V5.25A2.25 2.25 0 0 0 13.5 3h-3a2.25 2.25 0 0 0-2.25 2.25v.894m7.5 0a48.667 48.667 0 0 0-7.5 0"
                            />
                        </svg>
                        <span :class="collapsed ? 'lg:hidden' : ''">{{ item.title }}</span>
                    </Link>
                </li>
            </ul>
        </nav>

        <div class="border-t border-zinc-200/80 p-3">
            <a
                href="https://laravel.com/rust/docs"
                target="_blank"
                rel="noopener noreferrer"
                :title="collapsed ? 'Documentation' : undefined"
                :class="[
                    'mb-2 flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-sm text-zinc-600 transition hover:bg-zinc-200/70 hover:text-zinc-900',
                    collapsed ? 'lg:justify-center lg:px-2' : '',
                ]"
            >
                <svg class="size-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
                    <path
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        d="M12 6.042A8.967 8.967 0 0 0 6 3.75c-1.052 0-2.062.18-3 .512v14.25A8.987 8.987 0 0 1 6 18c2.305 0 4.408.867 6 2.292m0-14.25a8.966 8.966 0 0 1 6-2.292c1.052 0 2.062.18 3 .512v14.25A8.987 8.987 0 0 0 18 18a8.967 8.967 0 0 0-6 2.292m0-14.25v14.25"
                    />
                </svg>
                <span :class="collapsed ? 'lg:hidden' : ''">Documentation</span>
            </a>

            <div
                v-if="user"
                :class="[
                    'flex items-center justify-between gap-2 rounded-lg border border-zinc-200/80 bg-white p-2.5',
                    collapsed ? 'lg:justify-center lg:p-1.5' : '',
                ]"
            >
                <div :class="['flex min-w-0 items-center gap-2.5', collapsed ? 'lg:hidden' : '']">
                    <div
                        class="flex size-8 shrink-0 items-center justify-center rounded-md bg-zinc-900 text-xs font-semibold text-white"
                    >
                        {{ userInitials }}
                    </div>
                    <div class="min-w-0">
                        <p class="truncate text-xs font-semibold text-zinc-900">{{ user.name }}</p>
                        <p class="truncate text-[11px] text-zinc-500">{{ user.email }}</p>
                    </div>
                </div>

                <Link
                    href="/logout"
                    method="post"
                    as="button"
                    title="Log out"
                    class="shrink-0 cursor-pointer rounded-md p-1.5 text-zinc-500 transition hover:bg-zinc-100 hover:text-zinc-900"
                >
                    <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
                        <path
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            d="M15.75 9V5.25A2.25 2.25 0 0 0 13.5 3h-6a2.25 2.25 0 0 0-2.25 2.25v13.5A2.25 2.25 0 0 0 7.5 21h6a2.25 2.25 0 0 0 2.25-2.25V15m3 0 3-3m0 0-3-3m3 3H9"
                        />
                    </svg>
                </Link>
            </div>
        </div>
    </aside>
</template>
