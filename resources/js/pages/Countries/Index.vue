<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { ref } from 'vue';

import CountrySelect, { type CountryOption } from '../../components/CountrySelect.vue';
import AppLayout from '../../layouts/AppLayout.vue';
import type { BreadcrumbItem } from '../../types';

interface Country {
    id: number;
    name: string;
    flag: string;
    created_at: string;
    updated_at: string;
}

defineProps<{
    countries: Country[];
    countryOptions: CountryOption[];
}>();

const breadcrumbs: BreadcrumbItem[] = [
    {
        title: 'Countries',
        href: '/countries',
    },
];

const showCreateModal = ref(false);

const form = useForm({
    flag: '',
});

function codeToFlag(code: string): string {
    const normalized = code.trim().toUpperCase();
    if (!/^[A-Z]{2}$/.test(normalized)) {
        return code;
    }
    return String.fromCodePoint(...[...normalized].map((char) => 127397 + char.charCodeAt(0)));
}

function openCreateModal() {
    form.reset();
    form.clearErrors();
    showCreateModal.value = true;
}

function closeCreateModal() {
    showCreateModal.value = false;
}

function submit() {
    form.post('/countries', {
        onSuccess: () => {
            closeCreateModal();
        },
    });
}
</script>

<template>
    <Head title="Countries" />

    <AppLayout :breadcrumbs="breadcrumbs">
        <template #header-actions>
            <button
                type="button"
                class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg bg-zinc-900 px-3.5 py-1.5 text-sm font-medium text-white transition hover:bg-zinc-800"
                @click="openCreateModal"
            >
                <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path stroke-linecap="round" stroke-linejoin="round" d="M12 4.5v15m7.5-7.5h-15" />
                </svg>
                <span>Add country</span>
            </button>
        </template>

        <div
            v-if="countries.length === 0"
            class="flex min-h-[40vh] flex-col items-center justify-center rounded-xl border border-dashed border-zinc-200 bg-zinc-50/50 p-8 text-center"
        >
            <p class="text-sm font-medium text-zinc-900">No countries yet</p>
            <p class="mt-1 text-sm text-zinc-500">Click "Add country" to create your first country.</p>
        </div>

        <div v-else class="grid grid-cols-2 gap-2.5 sm:grid-cols-4 md:grid-cols-6 lg:grid-cols-8 xl:grid-cols-10">
            <div
                v-for="country in countries"
                :key="country.id"
                class="flex flex-col items-center justify-center gap-1.5 rounded-lg border border-zinc-200/80 bg-white p-3 text-center shadow-xs transition hover:border-zinc-300"
            >
                <span class="text-2xl leading-none" aria-hidden="true">{{ codeToFlag(country.flag) }}</span>
                <p class="line-clamp-1 text-xs font-medium text-zinc-900">{{ country.name }}</p>
            </div>
        </div>

        <Transition
            enter-active-class="transition duration-200 ease-out"
            enter-from-class="opacity-0"
            enter-to-class="opacity-100"
            leave-active-class="transition duration-150 ease-in"
            leave-from-class="opacity-100"
            leave-to-class="opacity-0"
        >
            <div
                v-if="showCreateModal"
                class="fixed inset-0 z-50 flex items-center justify-center bg-zinc-950/40 p-4 backdrop-blur-[2px]"
                @click.self="closeCreateModal"
            >
                <Transition
                    appear
                    enter-active-class="transition duration-200 ease-out"
                    enter-from-class="opacity-0 scale-110"
                    enter-to-class="opacity-100 scale-100"
                    leave-active-class="transition duration-150 ease-in"
                    leave-from-class="opacity-100 scale-100"
                    leave-to-class="opacity-0 scale-110"
                >
                    <div
                        v-if="showCreateModal"
                        class="w-full max-w-md rounded-2xl border border-zinc-200/80 bg-white p-6 shadow-xl"
                    >
                        <div class="mb-5 flex items-start justify-between gap-4">
                            <div>
                                <h2 class="text-lg font-semibold text-zinc-900">Add country</h2>
                                <p class="mt-0.5 text-sm text-zinc-500">Choose a country from the list below.</p>
                            </div>
                            <button
                                type="button"
                                class="rounded-md p-1 text-zinc-400 transition hover:bg-zinc-100 hover:text-zinc-700"
                                aria-label="Close modal"
                                @click="closeCreateModal"
                            >
                                <svg
                                    class="size-5"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="2"
                                >
                                    <path stroke-linecap="round" stroke-linejoin="round" d="M6 18 18 6M6 6l12 12" />
                                </svg>
                            </button>
                        </div>

                        <form class="flex flex-col gap-4" novalidate @submit.prevent="submit">
                            <div class="flex flex-col gap-1.5">
                                <label class="text-sm font-medium text-zinc-700">Country</label>
                                <CountrySelect
                                    v-model="form.flag"
                                    :options="countryOptions"
                                    :has-error="Boolean(form.errors.flag)"
                                />
                                <p v-if="form.errors.flag" class="text-xs font-medium text-red-600">
                                    {{ form.errors.flag }}
                                </p>
                            </div>

                            <div class="mt-2 flex items-center justify-end gap-2">
                                <button
                                    type="button"
                                    class="cursor-pointer rounded-lg border border-zinc-200 px-4 py-2 text-sm font-medium text-zinc-700 transition hover:bg-zinc-50"
                                    @click="closeCreateModal"
                                >
                                    Cancel
                                </button>
                                <button
                                    type="submit"
                                    :disabled="form.processing"
                                    class="cursor-pointer rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white transition hover:bg-zinc-800 disabled:cursor-not-allowed disabled:opacity-60"
                                >
                                    {{ form.processing ? 'Saving...' : 'Save country' }}
                                </button>
                            </div>
                        </form>
                    </div>
                </Transition>
            </div>
        </Transition>
    </AppLayout>
</template>
