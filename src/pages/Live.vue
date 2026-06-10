<template>
    <div class="flex h-full flex-col overflow-hidden bg-gray-100 text-gray-900 dark:bg-gray-950 dark:text-gray-100">
        <!-- Header bar -->
        <div class="flex items-center justify-between border-b border-gray-200 px-4 py-2 dark:border-white/10">
            <div>
                <h1 class="text-sm font-semibold">Treble Live</h1>
                <p class="text-xs text-gray-500 dark:text-gray-400">Live coding music in the terminal</p>
            </div>
        </div>

        <!-- Content area -->
        <div class="flex-1 space-y-4 p-4">
            <div class="flex items-center justify-between">
                <h2 class="text-sm font-medium">Live Editor</h2>
                <button class="rounded border border-indigo-500 px-3 py-1 text-xs text-indigo-500 transition hover:bg-indigo-500 hover:text-white">
                    <span class="animate-pulse">●</span> Play
                </button>
            </div>
        </div>
    </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';

const isPlaying = ref(false);

const play = () => {
    isPlaying.value = true;
};

const stop = () => {
    isPlaying.value = false;
};
</script>
