<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';

import AuthLayout from '../../layouts/AuthLayout.vue';

const form = useForm({
    name: '',
    email: '',
    password: '',
    password_confirmation: '',
});

const inputBaseClass =
    'w-full rounded-lg border bg-white px-3.5 py-2 text-sm text-zinc-900 placeholder:text-zinc-400 focus:outline-none focus:ring-2';
const inputNormalClass = 'border-zinc-200 focus:border-[#F53003] focus:ring-[#F53003]/15';
const inputErrorClass = 'border-red-500 focus:border-red-500 focus:ring-red-500/15';

function submit() {
    form.post('/register');
}
</script>

<template>
    <AuthLayout title="Create an account" subtitle="Enter your details to get started">
        <form class="flex flex-col gap-4" novalidate @submit.prevent="submit">
            <div class="flex flex-col gap-1.5">
                <label for="name" class="text-sm font-medium text-zinc-700">Name</label>
                <input
                    id="name"
                    v-model="form.name"
                    type="text"
                    autocomplete="name"
                    required
                    placeholder="Jane Doe"
                    :class="[inputBaseClass, form.errors.name ? inputErrorClass : inputNormalClass]"
                />
                <p v-if="form.errors.name" class="text-xs font-medium text-red-600">{{ form.errors.name }}</p>
            </div>

            <div class="flex flex-col gap-1.5">
                <label for="email" class="text-sm font-medium text-zinc-700">Email</label>
                <input
                    id="email"
                    v-model="form.email"
                    type="email"
                    autocomplete="email"
                    required
                    placeholder="you@example.com"
                    :class="[inputBaseClass, form.errors.email ? inputErrorClass : inputNormalClass]"
                />
                <p v-if="form.errors.email" class="text-xs font-medium text-red-600">{{ form.errors.email }}</p>
            </div>

            <div class="flex flex-col gap-1.5">
                <label for="password" class="text-sm font-medium text-zinc-700">Password</label>
                <input
                    id="password"
                    v-model="form.password"
                    type="password"
                    autocomplete="new-password"
                    required
                    placeholder="••••••••"
                    :class="[inputBaseClass, form.errors.password ? inputErrorClass : inputNormalClass]"
                />
                <p v-if="form.errors.password" class="text-xs font-medium text-red-600">{{ form.errors.password }}</p>
            </div>

            <div class="flex flex-col gap-1.5">
                <label for="password_confirmation" class="text-sm font-medium text-zinc-700">Confirm password</label>
                <input
                    id="password_confirmation"
                    v-model="form.password_confirmation"
                    type="password"
                    autocomplete="new-password"
                    required
                    placeholder="••••••••"
                    :class="[inputBaseClass, form.errors.password_confirmation ? inputErrorClass : inputNormalClass]"
                />
                <p v-if="form.errors.password_confirmation" class="text-xs font-medium text-red-600">
                    {{ form.errors.password_confirmation }}
                </p>
            </div>

            <button
                type="submit"
                :disabled="form.processing"
                class="mt-2 w-full cursor-pointer rounded-lg bg-zinc-900 px-4 py-2.5 text-sm font-medium text-white transition hover:bg-zinc-800 disabled:cursor-not-allowed disabled:opacity-60"
            >
                {{ form.processing ? 'Creating account...' : 'Create account' }}
            </button>

            <p class="pt-2 text-center text-sm text-zinc-500">
                Already have an account?
                <Link
                    href="/login"
                    class="font-medium text-zinc-900 underline decoration-zinc-300 underline-offset-4 transition hover:decoration-zinc-900"
                >
                    Sign in
                </Link>
            </p>
        </form>
    </AuthLayout>
</template>
