<script lang="ts">
  import { CheckCircle2, Circle, Target, Trash2, Plus } from 'lucide-svelte';
  import { store } from '../lib/stores.svelte';

  let title = $state('');

  let openCount = $derived(store.goals.filter((g) => !g.completed).length);
  let doneCount = $derived(store.goals.filter((g) => g.completed).length);

  function subjectFor(id: string | null) {
    if (!id) return null;
    return store.subjects.find((s) => s.id === id) ?? null;
  }

  async function submitGoal() {
    if (!title.trim()) return;
    await store.addGoal(title, store.selectedSubjectId);
    title = '';
  }
</script>

<div class="goals-wrap">
  <div class="summary-bar">
    <span>{openCount} open</span>
    <span>·</span>
    <span class="done-badge">{doneCount} done</span>
  </div>

  <form
    class="add-form"
    onsubmit={(e) => {
      e.preventDefault();
      void submitGoal();
    }}
  >
    <input
      class="glass-input"
      placeholder="Add a session or study goal..."
      bind:value={title}
    />
    <button class="glass-btn primary" type="submit" title="Add goal">
      <Plus size={16} />
    </button>
  </form>

  <div class="goal-list">
    {#if store.goals.length === 0}
      <p class="empty-hint">No goals yet. Set a clear focus target for your session!</p>
    {:else}
      {#each store.goals as goal (goal.id)}
        {@const sub = subjectFor(goal.subject_id)}
        {@const isActive = store.activeGoalId === goal.id}
        <div class="goal-item" class:completed={goal.completed} class:focused={isActive}>
          <button class="check-btn" onclick={() => store.toggleGoal(goal.id)}>
            {#if goal.completed}
              <CheckCircle2 size={17} color="var(--success)" />
            {:else}
              <Circle size={17} />
            {/if}
          </button>

          <div class="goal-content">
            <span class="goal-title">{goal.title}</span>
            {#if sub}
              <span class="subject-tag" style="border-color: {sub.color}55; color: {sub.color};">
                {sub.name}
              </span>
            {/if}
          </div>

          {#if !goal.completed}
            <button
              class="icon-btn"
              class:active-target={isActive}
              onclick={() => (store.activeGoalId = isActive ? null : goal.id)}
              title={isActive ? 'Unlink focus goal' : 'Link to active timer'}
            >
              <Target size={15} />
            </button>
          {/if}

          <button
            class="icon-btn danger"
            onclick={() => store.removeGoal(goal.id)}
            title="Delete goal"
          >
            <Trash2 size={14} />
          </button>
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .goals-wrap {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .summary-bar {
    display: flex;
    gap: 6px;
    font-size: 0.76rem;
    color: var(--text-secondary);
  }

  .done-badge {
    color: var(--success);
  }

  .add-form {
    display: flex;
    gap: 6px;
  }

  .goal-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 290px;
    overflow-y: auto;
  }

  .empty-hint {
    font-size: 0.8rem;
    color: var(--text-muted);
    text-align: center;
    padding: 16px 8px;
  }

  .goal-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid transparent;
    transition: background 0.15s, border-color 0.15s;
  }

  .goal-item.focused {
    border-color: rgba(240, 168, 104, 0.45);
    background: rgba(240, 168, 104, 0.1);
  }

  .goal-item.completed {
    opacity: 0.58;
  }

  .goal-item.completed .goal-title {
    text-decoration: line-through;
  }

  .check-btn {
    color: var(--text-secondary);
    display: grid;
    place-items: center;
    flex-shrink: 0;
  }

  .goal-content {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .goal-title {
    font-size: 0.85rem;
    word-break: break-word;
  }

  .subject-tag {
    align-self: flex-start;
    font-size: 0.68rem;
    padding: 1px 6px;
    border-radius: 999px;
    border: 1px solid;
  }

  .icon-btn {
    color: var(--text-muted);
    padding: 4px;
    border-radius: 6px;
    display: grid;
    place-items: center;
  }

  .icon-btn:hover {
    color: var(--text-primary);
    background: rgba(255, 255, 255, 0.08);
  }

  .icon-btn.active-target {
    color: var(--accent);
  }

  .icon-btn.danger:hover {
    color: var(--danger);
  }
</style>
