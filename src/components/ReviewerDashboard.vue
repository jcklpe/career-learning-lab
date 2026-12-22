<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue';

type Outcome = 'ready' | 'needs-practice';

interface Learner {
  learner_id: string;
  display_name: string;
  hired_on: string;
  outcome: Outcome | 'pending';
  reviewed_on: string | null;
  passed_on: string | null;
  days_to_readiness: number | null;
}

const labels = { pending: 'Pending', ready: 'Ready', 'needs-practice': 'Needs practice' };
const records = ref<Learner[]>([]);
const selected = ref<Learner>();
const editor = ref<HTMLElement>();
const outcome = ref<Outcome | ''>('');
const reviewedOn = ref('');
const loading = ref(true);
const saving = ref(false);
const loadError = ref('');
const saveError = ref('');
const saved = ref('');
const dateFormat = new Intl.DateTimeFormat('en-US', { dateStyle: 'medium', timeZone: 'UTC' });
const changed = computed(() =>
  outcome.value !== selected.value?.outcome || reviewedOn.value !== selected.value?.reviewed_on,
);

function formatDate(date: string | null) {
  return date ? dateFormat.format(new Date(`${date}T00:00:00Z`)) : '—';
}

async function load() {
  loading.value = true;
  loadError.value = '';
  try {
    const response = await fetch('/api/reviewer');
    if (response.status === 404) {
      loadError.value = 'Start the app in demo reviewer mode to load records.';
      return;
    }
    if (!response.ok) throw new Error();
    records.value = await response.json();
  } catch {
    loadError.value = 'Couldn’t load the demo records. Try again.';
  } finally {
    loading.value = false;
  }
}

function clearMessage() {
  saveError.value = '';
  saved.value = '';
}

async function edit(learner: Learner) {
  selected.value = learner;
  outcome.value = learner.outcome === 'pending' ? '' : learner.outcome;
  reviewedOn.value = learner.reviewed_on ?? '';
  clearMessage();
  await nextTick();
  editor.value?.focus();
}

async function save() {
  if (!selected.value || !outcome.value || !reviewedOn.value || !changed.value || saving.value) return;
  saving.value = true;
  clearMessage();
  try {
    const response = await fetch(`/api/reviewer/${encodeURIComponent(selected.value.learner_id)}`, {
      method: 'PUT',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ outcome: outcome.value, reviewed_on: reviewedOn.value }),
    });
    if (!response.ok) {
      const error = await response.json().catch(() => null);
      saveError.value = error?.message ?? 'Couldn’t save the review. Try again.';
      return;
    }
    const learner: Learner = await response.json();
    records.value = records.value.map((row) => row.learner_id === learner.learner_id ? learner : row);
    selected.value = learner;
    saved.value = 'Review saved.';
  } catch {
    saveError.value = 'Couldn’t reach the server. Try again.';
  } finally {
    saving.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="dashboard">
    <p v-if="loading" role="status">Loading demo learners…</p>
    <div v-else-if="loadError">
      <p role="alert">{{ loadError }}</p>
      <button type="button" @click="load">Try again</button>
    </div>
    <template v-else>
      <section aria-labelledby="learners-title">
        <h2 id="learners-title">Demo learners</h2>
        <p v-if="!records.length">No demo learners found.</p>
        <ul v-else class="learners">
          <li v-for="learner in records" :key="learner.learner_id" class="learner">
            <div class="learner-header">
              <h3>{{ learner.display_name }}</h3>
              <span class="outcome" :class="learner.outcome">{{ labels[learner.outcome] }}</span>
            </div>
            <dl>
              <div><dt>Hired</dt><dd>{{ formatDate(learner.hired_on) }}</dd></div>
              <div><dt>Reviewed</dt><dd>{{ formatDate(learner.reviewed_on) }}</dd></div>
              <div><dt>Passed</dt><dd>{{ formatDate(learner.passed_on) }}</dd></div>
              <div><dt>Days to readiness</dt><dd>{{ learner.days_to_readiness ?? '—' }}</dd></div>
            </dl>
            <button type="button" class="secondary" :disabled="saving"
              :aria-label="`Edit review for ${learner.display_name}`" @click="edit(learner)">
              Edit review
            </button>
          </li>
        </ul>
      </section>

      <section v-if="selected" class="editor" aria-labelledby="editor-title">
        <h2 id="editor-title" ref="editor" tabindex="-1">Edit review</h2>
        <p>{{ selected.display_name }}</p>
        <form @submit.prevent="save">
          <fieldset :disabled="saving">
            <label for="outcome">Outcome</label>
            <select id="outcome" v-model="outcome" required @change="clearMessage">
              <option value="" disabled>Choose an outcome</option>
              <option value="ready">Ready</option>
              <option value="needs-practice">Needs practice</option>
            </select>
            <label for="reviewed-on">Review date</label>
            <input id="reviewed-on" v-model="reviewedOn" type="date" :min="selected.hired_on" required @input="clearMessage">
          </fieldset>
          <button :disabled="!outcome || !reviewedOn || !changed || saving" type="submit">{{ saving ? 'Saving…' : 'Save review' }}</button>
          <p v-if="saveError" class="message error" role="alert">{{ saveError }}</p>
          <p class="message" role="status">{{ saved }}</p>
        </form>
      </section>
    </template>
  </div>
</template>

<style scoped lang="scss">
.dashboard {
  display: grid;
  grid-template-columns: minmax(0, 1.65fr) minmax(0, 1fr);
  gap: 1.5rem;
  align-items: start;
  margin-top: 1.5rem;
}

h2, h3 { margin: 0; }
h2 { font: 700 1.35rem/1.25 var(--heading-font); }
h3 { font-size: 1.125rem; }
.learners { display: grid; gap: .8rem; padding: 0; margin: 1rem 0 0; list-style: none; }

.learner, .editor {
  padding: 1rem;
  border-radius: .5rem;
  background: var(--panel);
}

.learner-header { display: flex; flex-wrap: wrap; align-items: baseline; gap: .4rem .75rem; }
.outcome { border-radius: 1rem; padding: .08rem .6rem; background: var(--white); font-size: .9rem; font-weight: 700; }
.ready { color: var(--accent-dark); background: var(--wash); }
.needs-practice { background: var(--warning-wash); }

dl { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: .65rem; margin: .75rem 0; }
dt { color: var(--muted); font-size: .875rem; }
dd { margin: 0; font-weight: 700; }

.editor { background: var(--wash); }
.editor p { margin: .5rem 0 0; }
fieldset { display: grid; gap: .35rem; border: 0; margin: .7rem 0; padding: 0; min-width: 0; }
label { font-weight: 700; }
label:not(:first-child) { margin-top: .5rem; }

input, select, button {
  min-height: 2.65rem;
  border: 1px solid var(--control-border);
  border-radius: .3rem;
  padding: .35rem .65rem;
  background: var(--white);
  color: var(--ink);
  font: inherit;
}

button {
  background: var(--accent);
  border-color: var(--accent);
  color: var(--white);
  font-weight: 700;
  cursor: pointer;
  &:hover:enabled { background: var(--accent-dark); color: var(--white); }
  &:disabled { opacity: .6; cursor: default; }
}

.secondary { background: var(--white); color: var(--accent-dark); }
.message { font-weight: 700; }
.error { color: #842b17; }

@media (max-width: 50rem) {
  .dashboard { grid-template-columns: minmax(0, 1fr); }
}

@media (max-width: 36rem) {
  dl { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}
</style>
