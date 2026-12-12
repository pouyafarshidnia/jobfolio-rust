<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import CountrySelect, { type CountryOption } from '../../components/CountrySelect.vue';

export interface DbCountryOption {
    id: number;
    code: string;
    name: string;
    flag: string;
}

export interface EnumOption {
    value: number;
    label: string;
}

export interface CurrencyOption {
    value: string;
    label: string;
    symbol: string;
}

const props = defineProps<{
    countries: DbCountryOption[];
    currencies: CurrencyOption[];
    salaryTypes: EnumOption[];
    jobTypes: EnumOption[];
}>();

const showCreateModal = ref(false);
const selectedCountryCode = ref('');

const form = useForm({
    country_id: null as number | null,
    company: '',
    position: '',
    currency: null as string | null,
    salary: null as number | null,
    salary_type: props.salaryTypes[0]?.value ?? 1,
    job_type: props.jobTypes[0]?.value ?? 1,
    link: '',
    applied_at: new Date().toISOString().slice(0, 10),
});

const countryOptions = computed<CountryOption[]>(() =>
    props.countries.map((country) => ({
        code: country.code,
        name: country.name,
        flag: country.flag,
    })),
);

const inputBaseClass =
    'w-full rounded-lg border bg-white px-3.5 py-2 text-sm text-zinc-900 placeholder:text-zinc-400 focus:outline-none focus:ring-2';
const inputNormalClass = 'border-zinc-200 focus:border-[#F53003] focus:ring-[#F53003]/15';
const inputErrorClass = 'border-red-500 focus:border-red-500 focus:ring-red-500/15';

function openCreateModal() {
    form.reset();
    form.clearErrors();
    selectedCountryCode.value = '';
    showCreateModal.value = true;
}

function closeCreateModal() {
    showCreateModal.value = false;
}

function handleCountrySelect(option: CountryOption) {
    const match = props.countries.find((country) => country.code === option.code);
    form.country_id = match ? match.id : null;
}

function submit() {
    form.post('/applications', {
        onSuccess: () => {
            closeCreateModal();
        },
    });
}
</script>

<template>
    <button
        type="button"
        class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg bg-zinc-900 px-3.5 py-1.5 text-sm font-medium text-white transition hover:bg-zinc-800"
        @click="openCreateModal"
    >
        <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M12 4.5v15m7.5-7.5h-15" />
        </svg>
        <span>Add application</span>
    </button>

    <Teleport to="body">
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
                        class="max-h-[90vh] w-full max-w-xl overflow-y-auto rounded-2xl border border-zinc-200/80 bg-white p-6 shadow-xl"
                    >
                        <div class="mb-5 flex items-start justify-between gap-4">
                            <div>
                                <h2 class="text-lg font-semibold text-zinc-900">Add application</h2>
                                <p class="mt-0.5 text-sm text-zinc-500">Track a new job application.</p>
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
                            <div class="grid gap-4 sm:grid-cols-2">
                                <div class="flex flex-col gap-1.5">
                                    <label for="app-company" class="text-sm font-medium text-zinc-700">Company</label>
                                    <input
                                        id="app-company"
                                        v-model="form.company"
                                        type="text"
                                        placeholder="Acme Corp"
                                        :class="[
                                            inputBaseClass,
                                            form.errors.company ? inputErrorClass : inputNormalClass,
                                        ]"
                                    />
                                    <p v-if="form.errors.company" class="text-xs font-medium text-red-600">
                                        {{ form.errors.company }}
                                    </p>
                                </div>

                                <div class="flex flex-col gap-1.5">
                                    <label for="app-position" class="text-sm font-medium text-zinc-700">Position</label>
                                    <input
                                        id="app-position"
                                        v-model="form.position"
                                        type="text"
                                        placeholder="Senior Rust Developer"
                                        :class="[
                                            inputBaseClass,
                                            form.errors.position ? inputErrorClass : inputNormalClass,
                                        ]"
                                    />
                                    <p v-if="form.errors.position" class="text-xs font-medium text-red-600">
                                        {{ form.errors.position }}
                                    </p>
                                </div>
                            </div>

                            <div class="flex flex-col gap-1.5">
                                <label class="text-sm font-medium text-zinc-700">Country</label>
                                <CountrySelect
                                    v-model="selectedCountryCode"
                                    :options="countryOptions"
                                    placeholder="Select a country..."
                                    :has-error="Boolean(form.errors.country_id)"
                                    @select="handleCountrySelect"
                                />
                                <p v-if="form.errors.country_id" class="text-xs font-medium text-red-600">
                                    {{ form.errors.country_id }}
                                </p>
                            </div>

                            <div class="grid gap-4 sm:grid-cols-[112px_1fr_1fr]">
                                <div class="flex flex-col gap-1.5">
                                    <label for="app-currency" class="text-sm font-medium text-zinc-700">Currency</label>
                                    <select
                                        id="app-currency"
                                        v-model="form.currency"
                                        :class="[
                                            inputBaseClass,
                                            form.errors.currency ? inputErrorClass : inputNormalClass,
                                        ]"
                                    >
                                        <option :value="null">Currency</option>
                                        <option
                                            v-for="item in currencies"
                                            :key="item.value"
                                            :value="item.value"
                                            :title="item.label"
                                        >
                                            {{ item.symbol }}
                                        </option>
                                    </select>
                                    <p v-if="form.errors.currency" class="text-xs font-medium text-red-600">
                                        {{ form.errors.currency }}
                                    </p>
                                </div>

                                <div class="flex flex-col gap-1.5">
                                    <label for="app-salary" class="text-sm font-medium text-zinc-700">Salary</label>
                                    <input
                                        id="app-salary"
                                        v-model.number="form.salary"
                                        type="number"
                                        min="0"
                                        placeholder="5000"
                                        :class="[
                                            inputBaseClass,
                                            form.errors.salary ? inputErrorClass : inputNormalClass,
                                        ]"
                                    />
                                    <p v-if="form.errors.salary" class="text-xs font-medium text-red-600">
                                        {{ form.errors.salary }}
                                    </p>
                                </div>

                                <div class="flex flex-col gap-1.5">
                                    <label for="app-salary-type" class="text-sm font-medium text-zinc-700"
                                        >Salary type</label
                                    >
                                    <select
                                        id="app-salary-type"
                                        v-model="form.salary_type"
                                        :class="[
                                            inputBaseClass,
                                            form.errors.salary_type ? inputErrorClass : inputNormalClass,
                                        ]"
                                    >
                                        <option v-for="item in salaryTypes" :key="item.value" :value="item.value">
                                            {{ item.label }}
                                        </option>
                                    </select>
                                    <p v-if="form.errors.salary_type" class="text-xs font-medium text-red-600">
                                        {{ form.errors.salary_type }}
                                    </p>
                                </div>
                            </div>

                            <div class="grid gap-4 sm:grid-cols-2">
                                <div class="flex flex-col gap-1.5">
                                    <label for="app-job-type" class="text-sm font-medium text-zinc-700">Job type</label>
                                    <select
                                        id="app-job-type"
                                        v-model="form.job_type"
                                        :class="[
                                            inputBaseClass,
                                            form.errors.job_type ? inputErrorClass : inputNormalClass,
                                        ]"
                                    >
                                        <option v-for="item in jobTypes" :key="item.value" :value="item.value">
                                            {{ item.label }}
                                        </option>
                                    </select>
                                    <p v-if="form.errors.job_type" class="text-xs font-medium text-red-600">
                                        {{ form.errors.job_type }}
                                    </p>
                                </div>

                                <div class="flex flex-col gap-1.5">
                                    <label for="app-applied-at" class="text-sm font-medium text-zinc-700"
                                        >Applied at</label
                                    >
                                    <input
                                        id="app-applied-at"
                                        v-model="form.applied_at"
                                        type="date"
                                        :class="[
                                            inputBaseClass,
                                            form.errors.applied_at ? inputErrorClass : inputNormalClass,
                                        ]"
                                    />
                                    <p v-if="form.errors.applied_at" class="text-xs font-medium text-red-600">
                                        {{ form.errors.applied_at }}
                                    </p>
                                </div>
                            </div>

                            <div class="flex flex-col gap-1.5">
                                <label for="app-link" class="text-sm font-medium text-zinc-700">Job link</label>
                                <input
                                    id="app-link"
                                    v-model="form.link"
                                    type="url"
                                    placeholder="https://example.com/jobs/123"
                                    :class="[inputBaseClass, form.errors.link ? inputErrorClass : inputNormalClass]"
                                />
                                <p v-if="form.errors.link" class="text-xs font-medium text-red-600">
                                    {{ form.errors.link }}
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
                                    {{ form.processing ? 'Saving...' : 'Save application' }}
                                </button>
                            </div>
                        </form>
                    </div>
                </Transition>
            </div>
        </Transition>
    </Teleport>
</template>
