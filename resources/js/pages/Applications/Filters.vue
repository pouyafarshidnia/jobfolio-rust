<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import CountrySelect, { type CountryOption } from '../../components/CountrySelect.vue';
import type { DbCountryOption } from './Header.vue';

export interface StatusOption {
    value: string;
    label: string;
}

export interface ApplicationFilters {
    search: string | null;
    status: string | null;
    country_id: number | null;
    applied_at: string | null;
    per_page: number;
}

const props = defineProps<{
    filters: ApplicationFilters;
    countries: DbCountryOption[];
    statuses: StatusOption[];
}>();

const perPageOptions = [10, 25, 50, 100, 500];

const search = ref(props.filters.search ?? '');
const status = ref(props.filters.status ?? '');
const countryId = ref<number | null>(props.filters.country_id ?? null);
const appliedAt = ref(props.filters.applied_at ?? '');
const perPage = ref(props.filters.per_page ?? 10);

const selectedCountryCode = ref(
    props.filters.country_id ? (props.countries.find((c) => c.id === props.filters.country_id)?.code ?? '') : '',
);

const countryOptions = computed<CountryOption[]>(() =>
    props.countries.map((country) => ({
        code: country.code,
        name: country.name,
        flag: country.flag,
    })),
);

const hasActiveFilters = computed(
    () =>
        Boolean(search.value.trim()) ||
        Boolean(status.value) ||
        countryId.value !== null ||
        Boolean(appliedAt.value) ||
        perPage.value !== 10,
);

let searchTimer: ReturnType<typeof setTimeout> | undefined;

function applyFilters() {
    const params: Record<string, string | number> = {};

    if (search.value.trim()) params.search = search.value.trim();
    if (status.value) params.status = status.value;
    if (countryId.value !== null) params.country_id = countryId.value;
    if (appliedAt.value) params.applied_at = appliedAt.value;
    if (perPage.value !== 10) params.per_page = perPage.value;

    router.get('/applications', params, {
        preserveState: true,
        preserveScroll: true,
        replace: true,
    });
}

watch(search, () => {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(applyFilters, 300);
});

watch([status, countryId, appliedAt, perPage], () => {
    applyFilters();
});

function handleCountrySelect(option: CountryOption) {
    const match = props.countries.find((country) => country.code === option.code);
    countryId.value = match ? match.id : null;
}

function handleCountryClear() {
    countryId.value = null;
}

function resetFilters() {
    clearTimeout(searchTimer);
    search.value = '';
    status.value = '';
    countryId.value = null;
    selectedCountryCode.value = '';
    appliedAt.value = '';
    perPage.value = 10;
    applyFilters();
}
</script>

<template>
    <div class="mb-4 rounded-xl border border-zinc-200/80 bg-white p-4 shadow-xs">
        <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-6">
            <div class="relative lg:col-span-2">
                <svg
                    class="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-zinc-400"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                >
                    <path
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        d="m21 21-5.197-5.197m0 0A7.5 7.5 0 1 0 5.196 5.196a7.5 7.5 0 0 0 10.607 10.607Z"
                    />
                </svg>
                <input
                    v-model="search"
                    type="search"
                    placeholder="Search by company..."
                    class="w-full rounded-lg border border-zinc-200 bg-white py-2 pl-9 pr-3.5 text-sm text-zinc-900 placeholder:text-zinc-400 focus:border-[#F53003] focus:outline-none focus:ring-2 focus:ring-[#F53003]/15"
                />
            </div>

            <div>
                <select
                    v-model="status"
                    class="w-full rounded-lg border border-zinc-200 bg-white px-3.5 py-2 text-sm text-zinc-900 focus:border-[#F53003] focus:outline-none focus:ring-2 focus:ring-[#F53003]/15"
                >
                    <option value="">All statuses</option>
                    <option v-for="item in statuses" :key="item.value" :value="item.value">
                        {{ item.label }}
                    </option>
                </select>
            </div>

            <div>
                <CountrySelect
                    v-model="selectedCountryCode"
                    :options="countryOptions"
                    placeholder="All countries"
                    clearable
                    @select="handleCountrySelect"
                    @clear="handleCountryClear"
                />
            </div>

            <div>
                <input
                    v-model="appliedAt"
                    type="date"
                    aria-label="Filter by applied date"
                    class="w-full rounded-lg border border-zinc-200 bg-white px-3.5 py-2 text-sm text-zinc-900 focus:border-[#F53003] focus:outline-none focus:ring-2 focus:ring-[#F53003]/15"
                />
            </div>

            <div class="flex items-center gap-2">
                <select
                    v-model.number="perPage"
                    aria-label="Rows per page"
                    class="w-full rounded-lg border border-zinc-200 bg-white px-3.5 py-2 text-sm text-zinc-900 focus:border-[#F53003] focus:outline-none focus:ring-2 focus:ring-[#F53003]/15"
                >
                    <option v-for="size in perPageOptions" :key="size" :value="size">{{ size }} / page</option>
                </select>

                <button
                    v-if="hasActiveFilters"
                    type="button"
                    title="Clear filters"
                    class="shrink-0 cursor-pointer rounded-lg border border-zinc-200 px-3 py-2 text-sm font-medium text-zinc-600 transition hover:bg-zinc-50 hover:text-zinc-900"
                    @click="resetFilters"
                >
                    Reset
                </button>
            </div>
        </div>
    </div>
</template>
