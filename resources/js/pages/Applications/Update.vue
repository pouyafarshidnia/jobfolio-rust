<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import CountrySelect, { type CountryOption } from '../../components/CountrySelect.vue';
import type { ApplicationItem } from '../../types';
import type { CurrencyOption, DbCountryOption, EnumOption } from './Header.vue';

const props = defineProps<{
    application: ApplicationItem | null;
    countries: DbCountryOption[];
    currencies: CurrencyOption[];
    salaryTypes: EnumOption[];
    jobTypes: EnumOption[];
}>();

const emit = defineEmits<{
    close: [];
}>();

const selectedCountryCode = ref('');

const form = useForm({
    country_id: null as number | null,
    company: '',
    position: '',
    currency: null as string | null,
    salary: null as number | null,
    salary_type: 1,
    job_type: 1,
    link: '',
    applied_at: '',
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

function toDateInputValue(value: string): string {
    const date = new Date(value);
    if (Number.isNaN(date.getTime())) {
        return value.slice(0, 10);
    }
    return date.toISOString().slice(0, 10);
}

watch(
    () => props.application,
    (app) => {
        if (!app) return;

        form.clearErrors();
        form.country_id = app.country_id;
        form.company = app.company;
        form.position = app.position;
        form.currency = app.currency;
        form.salary = app.salary;
        form.salary_type = app.salary_type;
        form.job_type = app.job_type;
        form.link = app.link;
        form.applied_at = toDateInputValue(app.applied_at);

        const matchedCountry = props.countries.find((c) => c.id === app.country_id);
        selectedCountryCode.value = matchedCountry?.code ?? '';
    },
);

function handleCountrySelect(option: CountryOption) {
    const match = props.countries.find((country) => country.code === option.code);
    form.country_id = match ? match.id : null;
}

function submit() {
    if (!props.application) return;

    form.put(`/applications/${props.application.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            emit('close');
        },
    });
}
</script>

<template>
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
                v-if="application"
                class="fixed inset-0 z-50 flex items-center justify-center bg-zinc-950/40 p-4 backdrop-blur-[2px]"
                @click.self="emit('close')"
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
                        v-if="application"
                        class="max-h-[90vh] w-full max-w-xl overflow-y-auto rounded-2xl border border-zinc-200/80 bg-white p-6 shadow-xl"
                    >
                        <div class="mb-5 flex items-start justify-between gap-4">
                            <div>
                                <h2 class="text-lg font-semibold text-zinc-900">Edit application</h2>
                                <p class="mt-0.5 text-sm text-zinc-500">Update the details for this application.</p>
                            </div>
                            <button
                                type="button"
                                class="rounded-md p-1 text-zinc-400 transition hover:bg-zinc-100 hover:text-zinc-700"
                                aria-label="Close modal"
                                @click="emit('close')"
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
                                    <label for="edit-app-company" class="text-sm font-medium text-zinc-700"
                                        >Company</label
                                    >
                                    <input
                                        id="edit-app-company"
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
                                    <label for="edit-app-position" class="text-sm font-medium text-zinc-700"
                                        >Position</label
                                    >
                                    <input
                                        id="edit-app-position"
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
                                    <label for="edit-app-currency" class="text-sm font-medium text-zinc-700"
                                        >Currency</label
                                    >
                                    <select
                                        id="edit-app-currency"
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
                                    <label for="edit-app-salary" class="text-sm font-medium text-zinc-700"
                                        >Salary</label
                                    >
                                    <input
                                        id="edit-app-salary"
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
                                    <label for="edit-app-salary-type" class="text-sm font-medium text-zinc-700">
                                        Salary type
                                    </label>
                                    <select
                                        id="edit-app-salary-type"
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
                                    <label for="edit-app-job-type" class="text-sm font-medium text-zinc-700"
                                        >Job type</label
                                    >
                                    <select
                                        id="edit-app-job-type"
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
                                    <label for="edit-app-applied-at" class="text-sm font-medium text-zinc-700">
                                        Applied at
                                    </label>
                                    <input
                                        id="edit-app-applied-at"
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
                                <label for="edit-app-link" class="text-sm font-medium text-zinc-700">Job link</label>
                                <input
                                    id="edit-app-link"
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
                                    @click="emit('close')"
                                >
                                    Cancel
                                </button>
                                <button
                                    type="submit"
                                    :disabled="form.processing"
                                    class="cursor-pointer rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white transition hover:bg-zinc-800 disabled:cursor-not-allowed disabled:opacity-60"
                                >
                                    {{ form.processing ? 'Updating...' : 'Update application' }}
                                </button>
                            </div>
                        </form>
                    </div>
                </Transition>
            </div>
        </Transition>
    </Teleport>
</template>
