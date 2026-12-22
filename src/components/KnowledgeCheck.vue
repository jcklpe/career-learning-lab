<script setup lang="ts">
import { onMounted, ref } from 'vue';

interface Feedback {
  correct: boolean;
  explanation: string;
}

defineProps<{
  scenario: string;
  choices: { id: string; label: string }[];
}>();

const selected = ref('');
const feedback = ref<Feedback | null>(null);
const error = ref('');
const pending = ref(false);
const ready = ref(false);
onMounted(() => { ready.value = true; });

function clearFeedback() {
  feedback.value = null;
  error.value = '';
}

async function submit() {
  if (!selected.value || pending.value) return;

  clearFeedback();
  pending.value = true;
  try {
    const response = await fetch('/api/lessons/enterprise-resources/check', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ choice: selected.value }),
    });
    if (!response.ok) throw new Error('Could not grade the response');
    feedback.value = await response.json();
  } catch {
    error.value = 'We couldn’t check your answer. Try again in a moment.';
  } finally {
    pending.value = false;
  }
}
</script>

<template>
  <form @submit.prevent="submit">
    <fieldset :disabled="!ready || pending">
      <legend>{{ scenario }}</legend>
      <label v-for="choice in choices" :key="choice.id" class="choice">
        <input v-model="selected" type="radio" name="choice" :value="choice.id" @change="clearFeedback">
        <span>{{ choice.label }}</span>
      </label>
    </fieldset>

    <button type="submit" :disabled="!selected || pending">
      {{ pending ? 'Checking…' : 'Check answer' }}
    </button>

    <div role="status">
      <div v-if="feedback" class="feedback" :class="{ correct: feedback.correct }">
        <strong>{{ feedback.correct ? 'That’s right.' : 'Try another option.' }}</strong>
        <p>{{ feedback.explanation }}</p>
      </div>
      <p v-if="error" class="feedback">{{ error }}</p>
    </div>
  </form>
</template>

<style scoped lang="scss">
fieldset {
  display: grid;
  gap: .65rem;
  min-inline-size: 0;
  margin: 0;
  padding: 0;
  border: 0;
}

legend {
  margin-bottom: 1.15rem;
  padding: 0;
  font-size: 1.0625rem;
  font-weight: 650;
}

.choice {
  display: flex;
  align-items: baseline;
  gap: .8rem;
  padding: .75rem 1rem;
  border: 1px solid var(--control-border);
  border-radius: .35rem;
  background: var(--white);
  cursor: pointer;

  &:hover { border-color: var(--accent); }

  &:has(:checked) {
    border-color: var(--accent);
    background: var(--wash);
  }
}

input {
  flex-shrink: 0;
  margin: 0;
  accent-color: var(--accent);
}

button {
  margin-top: 1.2rem;
  padding: .65rem 1.1rem;
  border: 1px solid transparent;
  border-radius: .3rem;
  background: var(--accent);
  color: var(--white);
  font: inherit;
  font-weight: 700;
  cursor: pointer;

  &:hover:enabled { background: var(--accent-dark); }

  &:disabled {
    background: var(--panel);
    color: var(--muted);
    cursor: default;
  }
}

.feedback {
  margin: 1rem 0 0;
  border: 1px solid var(--warning);
  padding: .65rem .9rem;
  background: var(--warning-wash);
  border-radius: .35rem;

  &.correct {
    border-color: var(--accent);
    background: var(--white);
  }

  p { margin: .15rem 0 0; }
}
</style>
