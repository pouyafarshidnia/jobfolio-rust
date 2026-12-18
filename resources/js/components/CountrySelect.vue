<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue';

export interface CountryOption {
    code: string;
    name: string;
    flag: string;
}

const props = withDefaults(
    defineProps<{
        modelValue: string;
        options: CountryOption[];
        placeholder?: string;
        hasError?: boolean;
        clearable?: boolean;
    }>(),
    {
        placeholder: 'Select a country...',
        hasError: false,
        clearable: false,
    },
);

const emit = defineEmits<{
    'update:modelValue': [value: string];
    select: [option: CountryOption];
    clear: [];
}>();

const open = ref(false);
const search = ref('');
const containerRef = ref<HTMLElement | null>(null);
const searchInputRef = ref<HTMLInputElement | null>(null);

const selectedOption = computed(() => props.options.find((option) => option.code === props.modelValue) ?? null);

const filteredOptions = computed(() => {
    const query = search.value.trim().toLowerCase();
    if (!query) return props.options;

    return props.options.filter(
        (option) => option.name.toLowerCase().includes(query) || option.code.toLowerCase().includes(query),
    );
});

async function toggle() {
    open.value = !open.value;
    if (open.value) {
        search.value = '';
        await nextTick();
        searchInputRef.value?.focus();
    }
}

function choose(option: CountryOption) {
    emit('update:modelValue', option.code);
    emit('select', option);
    open.value = false;
}

function clearSelection() {
    emit('update:modelValue', '');
    emit('clear');
    open.value = false;
}

function handleClickOutside(event: MouseEvent) {
    if (open.value && containerRef.value && !containerRef.value.contains(event.target as Node)) {
        open.value = false;
    }
}

onMounted(() => {
    document.addEventListener('mousedown', handleClickOutside);
});

onUnmounted(() => {
    document.removeEventListener('mousedown', handleClickOutside);
});
</script>

<template>
    <div ref="containerRef" class="relative">
        <button
            type="button"
            :class="[
                'flex w-full cursor-pointer items-center justify-between gap-2 rounded-lg border bg-white px-3.5 py-2 text-left text-sm transition focus:outline-none focus:ring-2',
                hasError
                    ? 'border-red-500 focus:border-red-500 focus:ring-red-500/15'
                    : 'border-zinc-200 focus:border-[#F53003] focus:ring-[#F53003]/15',
            ]"
            @click="toggle"
        >
            <span v-if="selectedOption" class="flex min-w-0 items-center gap-2 text-zinc-900">
                <span class="text-lg leading-none">{{ selectedOption.flag }}</span>
                <span class="truncate">{{ selectedOption.name }}</span>
            </span>
            <span v-else class="text-zinc-400">{{ placeholder }}</span>

            <span class="flex shrink-0 items-center gap-1">
                <span
                    v-if="clearable && selectedOption"
                    role="button"
                    aria-label="Clear country"
                    class="rounded p-0.5 text-zinc-400 transition hover:bg-zinc-100 hover:text-zinc-700"
                    @click.stop="clearSelection"
                >
                    <svg class="size-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <path stroke-linecap="round" stroke-linejoin="round" d="M6 18 18 6M6 6l12 12" />
                    </svg>
                </span>
                <svg
                    :class="['size-4 shrink-0 text-zinc-400 transition-transform', open ? 'rotate-180' : '']"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                >
                    <path stroke-linecap="round" stroke-linejoin="round" d="m19.5 8.25-7.5 7.5-7.5-7.5" />
                </svg>
            </span>
        </button>

        <Transition
            enter-active-class="transition duration-150 ease-out"
            enter-from-class="opacity-0 scale-95"
            enter-to-class="opacity-100 scale-100"
            leave-active-class="transition duration-100 ease-in"
            leave-from-class="opacity-100 scale-100"
            leave-to-class="opacity-0 scale-95"
        >
            <div
                v-if="open"
                class="absolute left-0 right-0 z-20 mt-1.5 overflow-hidden rounded-xl border border-zinc-200 bg-white shadow-lg"
            >
                <div class="border-b border-zinc-100 p-2">
                    <div class="relative">
                        <svg
                            class="pointer-events-none absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-zinc-400"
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
                            ref="searchInputRef"
                            v-model="search"
                            type="text"
                            placeholder="Search countries..."
                            class="w-full rounded-lg border border-zinc-200 bg-zinc-50/70 py-1.5 pl-8 pr-3 text-sm text-zinc-900 placeholder:text-zinc-400 focus:border-zinc-400 focus:bg-white focus:outline-none"
                            @keydown.esc.stop="open = false"
                        />
                    </div>
                </div>

                <ul class="max-h-60 overflow-y-auto p-1">
                    <li v-if="filteredOptions.length === 0" class="px-3 py-4 text-center text-sm text-zinc-500">
                        No countries match "{{ search }}"
                    </li>

                    <li v-for="option in filteredOptions" :key="option.code">
                        <button
                            type="button"
                            :class="[
                                'flex w-full cursor-pointer items-center justify-between gap-2 rounded-lg px-2.5 py-2 text-left text-sm transition',
                                option.code === modelValue
                                    ? 'bg-zinc-900 text-white'
                                    : 'text-zinc-700 hover:bg-zinc-100 hover:text-zinc-900',
                            ]"
                            @click="choose(option)"
                        >
                            <span class="flex min-w-0 items-center gap-2.5">
                                <span class="text-lg leading-none">{{ option.flag }}</span>
                                <span class="truncate">{{ option.name }}</span>
                            </span>
                            <span
                                :class="[
                                    'shrink-0 text-xs uppercase',
                                    option.code === modelValue ? 'text-zinc-300' : 'text-zinc-400',
                                ]"
                            >
                                {{ option.code }}
                            </span>
                        </button>
                    </li>
                </ul>
            </div>
        </Transition>
    </div>
</template>
