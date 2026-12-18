<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import Pagination from '../../components/Pagination.vue';
import AppLayout from '../../layouts/AppLayout.vue';
import type { ApplicationItem, ApplicationStatusKey, BreadcrumbItem, Paginated } from '../../types';
import Filters, { type ApplicationFilters, type StatusOption } from './Filters.vue';
import Header, { type CurrencyOption, type DbCountryOption, type EnumOption } from './Header.vue';
import Update from './Update.vue';

const props = defineProps<{
    applications: Paginated<ApplicationItem>;
    countries: DbCountryOption[];
    currencies: CurrencyOption[];
    statuses: StatusOption[];
    filters: ApplicationFilters;
    salaryTypes: EnumOption[];
    jobTypes: EnumOption[];
}>();

const editingApplication = ref<ApplicationItem | null>(null);

const breadcrumbs: BreadcrumbItem[] = [
    {
        title: 'Applications',
        href: '/applications',
    },
];

const MONTHS = [
    'January',
    'February',
    'March',
    'April',
    'May',
    'June',
    'July',
    'August',
    'September',
    'October',
    'November',
    'December',
];

const STATUS_META: Record<ApplicationStatusKey, { badgeClass: string; dotClass: string }> = {
    pending: {
        badgeClass: 'bg-amber-50 text-amber-700 ring-amber-600/20',
        dotClass: 'bg-amber-500',
    },
    processing: {
        badgeClass: 'bg-blue-50 text-blue-700 ring-blue-600/20',
        dotClass: 'bg-blue-500',
    },
    approved: {
        badgeClass: 'bg-emerald-50 text-emerald-700 ring-emerald-600/20',
        dotClass: 'bg-emerald-500',
    },
    rejected: {
        badgeClass: 'bg-red-50 text-red-700 ring-red-600/20',
        dotClass: 'bg-red-500',
    },
};

const countryMap = computed(() => new Map(props.countries.map((c) => [c.id, c])));
const currencyMap = computed(() => new Map(props.currencies.map((c) => [c.value, c.symbol])));
const salaryTypeMap = computed(() => new Map(props.salaryTypes.map((s) => [s.value, s.label])));
const jobTypeMap = computed(() => new Map(props.jobTypes.map((j) => [j.value, j.label])));

function formatAppliedAt(value: string): string {
    const date = new Date(value);
    if (Number.isNaN(date.getTime())) return value;

    const day = date.getUTCDate();
    const month = MONTHS[date.getUTCMonth()];
    const year = date.getUTCFullYear();
    return `${day} ${month}, ${year}`;
}

function formatSalary(application: ApplicationItem): string | null {
    if (application.salary === null) return null;

    const symbol = application.currency
        ? (currencyMap.value.get(application.currency) ?? `${application.currency} `)
        : '';
    const amount = application.salary.toLocaleString('en-US');
    const period = salaryTypeMap.value.get(application.salary_type);

    return period ? `${symbol}${amount} / ${period}` : `${symbol}${amount}`;
}

function rowNumber(index: number): number {
    return (props.applications.from ?? 1) + index;
}

type LinkType = 'linkedin' | 'gmail' | 'url' | 'none';

function getLinkType(link: string): LinkType {
    const value = link?.trim().toLowerCase() ?? '';
    if (!value) return 'none';
    if (value.includes('gmail') || value.includes('mail.google')) return 'gmail';
    if (
        value.includes('linkedin') ||
        value.includes('linkeidn') ||
        value.includes('easy apply') ||
        value.includes('easy epply') ||
        value.includes('east apply')
    ) {
        return 'linkedin';
    }
    return 'url';
}

function getStatusMeta(status: ApplicationStatusKey) {
    return (
        STATUS_META[status] ?? {
            badgeClass: 'bg-zinc-100 text-zinc-700 ring-zinc-500/20',
            dotClass: 'bg-zinc-400',
        }
    );
}
</script>

<template>
    <Head title="Applications" />

    <AppLayout :breadcrumbs="breadcrumbs">
        <template #header-actions>
            <Header :countries="countries" :currencies="currencies" :salary-types="salaryTypes" :job-types="jobTypes" />
        </template>

        <Filters :filters="filters" :countries="countries" :statuses="statuses" />

        <div
            v-if="applications.data.length === 0"
            class="flex min-h-[40vh] flex-col items-center justify-center rounded-xl border border-dashed border-zinc-200 bg-zinc-50/50 p-8 text-center"
        >
            <p class="text-sm font-medium text-zinc-900">No applications yet</p>
            <p class="mt-1 text-sm text-zinc-500">Click "Add application" to track your first job application.</p>
        </div>

        <div v-else class="overflow-hidden rounded-xl border border-zinc-200/80 bg-white shadow-xs">
            <div class="overflow-x-auto">
                <table class="min-w-full divide-y divide-zinc-200/80 text-left text-sm">
                    <thead class="bg-zinc-50/80 text-xs font-medium uppercase tracking-wider text-zinc-500">
                        <tr>
                            <th scope="col" class="w-12 px-5 py-3.5">#</th>
                            <th scope="col" class="px-5 py-3.5">Company</th>
                            <th scope="col" class="px-5 py-3.5">Position</th>
                            <th scope="col" class="px-5 py-3.5">Country</th>
                            <th scope="col" class="px-5 py-3.5">Job type</th>
                            <th scope="col" class="px-5 py-3.5">Salary</th>
                            <th scope="col" class="px-5 py-3.5">Applied at</th>
                            <th scope="col" class="px-5 py-3.5">Status</th>
                            <th scope="col" class="px-5 py-3.5 text-right">Operation</th>
                        </tr>
                    </thead>

                    <tbody class="divide-y divide-zinc-100 bg-white">
                        <tr
                            v-for="(application, index) in applications.data"
                            :key="application.id"
                            class="transition hover:bg-zinc-50/70"
                        >
                            <td class="whitespace-nowrap px-5 py-3.5 text-xs font-medium text-zinc-400">
                                {{ rowNumber(index) }}
                            </td>
                            <td class="whitespace-nowrap px-5 py-3.5 font-medium text-zinc-900">
                                <a
                                    v-if="getLinkType(application.link) === 'url'"
                                    :href="application.link"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="inline-flex items-center gap-1.5 hover:text-[#F53003]"
                                >
                                    <span>{{ application.company }}</span>
                                    <svg
                                        class="size-3.5 text-zinc-400"
                                        viewBox="0 0 24 24"
                                        fill="none"
                                        stroke="currentColor"
                                        stroke-width="2"
                                    >
                                        <path
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            d="M13.5 6H5.25A2.25 2.25 0 0 0 3 8.25v10.5A2.25 2.25 0 0 0 5.25 21h10.5A2.25 2.25 0 0 0 18 18.75V10.5m-10.5 6L21 3m0 0h-5.25M21 3v5.25"
                                        />
                                    </svg>
                                </a>
                                <span
                                    v-else-if="getLinkType(application.link) === 'linkedin'"
                                    class="inline-flex items-center gap-1.5"
                                    :title="application.link"
                                >
                                    <span>{{ application.company }}</span>
                                    <svg
                                        class="size-3.5 shrink-0 text-[#0A66C2]"
                                        viewBox="0 0 24 24"
                                        fill="currentColor"
                                    >
                                        <path
                                            d="M19 3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14m-.5 15.5v-5.3a3.26 3.26 0 0 0-3.26-3.26c-.85 0-1.84.52-2.28 1.3v-1.11h-2.79v8.37h2.79v-4.93c0-.77.62-1.4 1.39-1.4a1.4 1.4 0 0 1 1.4 1.4v4.93h2.75M6.88 8.56a1.68 1.68 0 0 0 1.68-1.68c0-.93-.75-1.69-1.68-1.69a1.69 1.69 0 0 0-1.69 1.69c0 .93.76 1.68 1.69 1.68m1.39 9.94v-8.37H5.5v8.37h2.77Z"
                                        />
                                    </svg>
                                </span>
                                <span
                                    v-else-if="getLinkType(application.link) === 'gmail'"
                                    class="inline-flex items-center gap-1.5"
                                    :title="application.link"
                                >
                                    <span>{{ application.company }}</span>
                                    <svg
                                        class="size-3.5 shrink-0 text-[#EA4335]"
                                        viewBox="0 0 24 24"
                                        fill="currentColor"
                                    >
                                        <path
                                            d="M20 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V6c0-1.1-.9-2-2-2Zm0 4-8 5-8-5V6l8 5 8-5v2Z"
                                        />
                                    </svg>
                                </span>
                                <span v-else>{{ application.company }}</span>
                            </td>

                            <td class="whitespace-nowrap px-5 py-3.5 text-zinc-700">
                                {{ application.position }}
                            </td>

                            <td class="whitespace-nowrap px-5 py-3.5 text-zinc-700">
                                <span
                                    v-if="countryMap.get(application.country_id)"
                                    class="inline-flex items-center gap-2"
                                >
                                    <span class="text-base leading-none">{{
                                        countryMap.get(application.country_id)?.flag
                                    }}</span>
                                    <span>{{ countryMap.get(application.country_id)?.name }}</span>
                                </span>
                                <span v-else class="text-zinc-400">—</span>
                            </td>

                            <td class="whitespace-nowrap px-5 py-3.5">
                                <span
                                    class="inline-flex items-center rounded-md bg-zinc-100 px-2 py-0.5 text-xs font-medium text-zinc-700"
                                >
                                    {{ jobTypeMap.get(application.job_type) ?? '—' }}
                                </span>
                            </td>

                            <td class="whitespace-nowrap px-5 py-3.5 text-zinc-700">
                                <span v-if="formatSalary(application)">{{ formatSalary(application) }}</span>
                                <span v-else class="text-zinc-400">—</span>
                            </td>

                            <td class="whitespace-nowrap px-5 py-3.5 text-zinc-600">
                                {{ formatAppliedAt(application.applied_at) }}
                            </td>

                            <td class="whitespace-nowrap px-5 py-3.5">
                                <span
                                    :class="[
                                        'inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 text-xs font-medium ring-1 ring-inset',
                                        getStatusMeta(application.status).badgeClass,
                                    ]"
                                >
                                    <span
                                        :class="['size-1.5 rounded-full', getStatusMeta(application.status).dotClass]"
                                    />
                                    {{ application.status_label }}
                                </span>
                            </td>

                            <td class="whitespace-nowrap px-5 py-3.5 text-right">
                                <div class="inline-flex items-center justify-end gap-1.5">
                                    <Link
                                        v-if="application.pending"
                                        :href="`/applications/${application.id}/process`"
                                        method="put"
                                        as="button"
                                        preserve-scroll
                                        title="Mark as processing"
                                        class="inline-flex cursor-pointer items-center justify-center rounded-lg bg-amber-50 p-1.5 text-amber-600 ring-1 ring-inset ring-amber-600/20 transition hover:bg-amber-100 hover:text-amber-700"
                                    >
                                        <svg
                                            class="size-4"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            stroke-width="2"
                                        >
                                            <path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99"
                                            />
                                        </svg>
                                    </Link>
                                    <template v-else-if="application.processing">
                                        <Link
                                            :href="`/applications/${application.id}/approve`"
                                            method="put"
                                            as="button"
                                            preserve-scroll
                                            title="Approve"
                                            class="inline-flex cursor-pointer items-center justify-center rounded-lg bg-emerald-50 p-1.5 text-emerald-600 ring-1 ring-inset ring-emerald-600/20 transition hover:bg-emerald-100 hover:text-emerald-700"
                                        >
                                            <svg
                                                class="size-4"
                                                viewBox="0 0 24 24"
                                                fill="none"
                                                stroke="currentColor"
                                                stroke-width="2"
                                            >
                                                <path
                                                    stroke-linecap="round"
                                                    stroke-linejoin="round"
                                                    d="m4.5 12.75 6 6 9-13.5"
                                                />
                                            </svg>
                                        </Link>
                                        <Link
                                            :href="`/applications/${application.id}/reject`"
                                            method="put"
                                            as="button"
                                            preserve-scroll
                                            title="Reject"
                                            class="inline-flex cursor-pointer items-center justify-center rounded-lg bg-red-50 p-1.5 text-red-600 ring-1 ring-inset ring-red-600/20 transition hover:bg-red-100 hover:text-red-700"
                                        >
                                            <svg
                                                class="size-4"
                                                viewBox="0 0 24 24"
                                                fill="none"
                                                stroke="currentColor"
                                                stroke-width="2"
                                            >
                                                <path
                                                    stroke-linecap="round"
                                                    stroke-linejoin="round"
                                                    d="M6 18 18 6M6 6l12 12"
                                                />
                                            </svg>
                                        </Link>
                                    </template>

                                    <button
                                        type="button"
                                        title="Edit"
                                        class="inline-flex cursor-pointer items-center justify-center rounded-lg bg-zinc-100 p-1.5 text-zinc-600 ring-1 ring-inset ring-zinc-300/60 transition hover:bg-zinc-200 hover:text-zinc-900"
                                        @click="editingApplication = application"
                                    >
                                        <svg
                                            class="size-4"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            stroke-width="2"
                                        >
                                            <path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                d="m16.862 4.487 1.687-1.688a1.875 1.875 0 1 1 2.652 2.652L10.582 16.07a4.5 4.5 0 0 1-1.897 1.13L6 18l.8-2.685a4.5 4.5 0 0 1 1.13-1.897l8.932-8.931Zm0 0L19.5 7.125"
                                            />
                                        </svg>
                                    </button>
                                </div>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>

            <Pagination
                :links="applications.links"
                :from="applications.from"
                :to="applications.to"
                :total="applications.total"
                :last-page="applications.last_page"
            />
        </div>

        <Update
            :application="editingApplication"
            :countries="countries"
            :currencies="currencies"
            :salary-types="salaryTypes"
            :job-types="jobTypes"
            @close="editingApplication = null"
        />
    </AppLayout>
</template>
