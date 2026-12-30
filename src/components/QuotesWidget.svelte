<script lang="ts">
  import { onMount } from 'svelte';
  import { RefreshCw } from 'lucide-svelte';

  type Category = 'all' | 'buddhism' | 'yoga' | 'focus';

  interface QuoteItem {
    text: string;
    author: string;
    category: Exclude<Category, 'all'>;
  }

  const QUOTES: QuoteItem[] = [
    // Buddhism
    {
      text: 'The mind is everything. What you think, you become.',
      author: 'Buddha (Dhammapada)',
      category: 'buddhism',
    },
    {
      text: 'Do not dwell in the past, do not dream of the future — concentrate the mind on the present moment.',
      author: 'Buddha',
      category: 'buddhism',
    },
    {
      text: 'Peace comes from within. Do not seek it without.',
      author: 'Buddha',
      category: 'buddhism',
    },
    {
      text: 'Drop by drop is the water pot filled.',
      author: 'Buddha (Dhammapada)',
      category: 'buddhism',
    },
    {
      text: 'No one saves us but ourselves. We ourselves must walk the path.',
      author: 'Buddha',
      category: 'buddhism',
    },
    {
      text: 'Breathing in, I calm body and mind. Breathing out, I smile. Dwelling in the present moment, I know this is the only moment.',
      author: 'Thich Nhat Hanh',
      category: 'buddhism',
    },
    {
      text: 'Mindfulness means being awake. It means knowing what you are doing.',
      author: 'Thich Nhat Hanh',
      category: 'buddhism',
    },
    {
      text: 'In the beginner’s mind there are many possibilities, but in the expert’s there are few.',
      author: 'Shunryu Suzuki',
      category: 'buddhism',
    },
    {
      text: 'When sitting, just sit. When walking, just walk. Above all, don’t wobble.',
      author: 'Zen Master Yunmen',
      category: 'buddhism',
    },
    {
      text: 'A calm mind brings inner strength and self-confidence, which is essential for good health.',
      author: 'Dalai Lama',
      category: 'buddhism',
    },
    {
      text: 'If a problem can be solved, what use is worrying? If it cannot be solved, worrying is of no use either.',
      author: 'Shantideva',
      category: 'buddhism',
    },
    {
      text: 'Pain is inevitable. Suffering is optional.',
      author: 'Buddhist Proverb',
      category: 'buddhism',
    },
    {
      text: 'He who conquers others is strong; he who conquers himself is mighty.',
      author: 'Laozi (Tao Te Ching)',
      category: 'buddhism',
    },
    {
      text: 'Muddy water is best cleared by leaving it alone.',
      author: 'Laozi',
      category: 'buddhism',
    },

    // Yoga
    {
      text: 'Yoga is the stilling of the fluctuations of the mind (Yogas chitta vritti nirodhah).',
      author: 'Patanjali (Yoga Sutra 1.2)',
      category: 'yoga',
    },
    {
      text: 'Practice becomes firmly grounded when cultivated continuously over a long time with devotion.',
      author: 'Patanjali (Yoga Sutra 1.14)',
      category: 'yoga',
    },
    {
      text: 'Posture should be steady and comfortable (Sthira Sukham Asanam).',
      author: 'Patanjali (Yoga Sutra 2.46)',
      category: 'yoga',
    },
    {
      text: 'From contentment (Santosha) arises unsurpassed happiness.',
      author: 'Patanjali (Yoga Sutra 2.42)',
      category: 'yoga',
    },
    {
      text: 'Yoga teaches us to cure what need not be endured and endure what cannot be cured.',
      author: 'B.K.S. Iyengar',
      category: 'yoga',
    },
    {
      text: 'The rhythm of the body, the melody of the mind, and the harmony of the soul create the symphony of life.',
      author: 'B.K.S. Iyengar',
      category: 'yoga',
    },
    {
      text: 'Words cannot convey the value of yoga — it has to be experienced.',
      author: 'B.K.S. Iyengar',
      category: 'yoga',
    },
    {
      text: 'All power is within you; you can do anything and everything.',
      author: 'Swami Vivekananda',
      category: 'yoga',
    },
    {
      text: 'Take up one idea. Make that one idea your life — think of it, dream of it, live on that idea.',
      author: 'Swami Vivekananda',
      category: 'yoga',
    },
    {
      text: 'Silence is the altar of spirit. In stillness, clarity grows.',
      author: 'Paramahansa Yogananda',
      category: 'yoga',
    },
    {
      text: 'You have a right to action, but never to its fruits. Act with full devotion, free from attachment.',
      author: 'Bhagavad Gita (2.47)',
      category: 'yoga',
    },
    {
      text: 'Yoga is skill in action and equanimity of mind.',
      author: 'Bhagavad Gita (2.48–50)',
      category: 'yoga',
    },
    {
      text: 'The only way out is in.',
      author: 'Sadhguru',
      category: 'yoga',
    },
    {
      text: 'Practice, and all is coming.',
      author: 'Sri K. Pattabhi Jois',
      category: 'yoga',
    },

    // Focus & Stoicism
    {
      text: 'You have power over your mind — not outside events. Realize this, and you will find strength.',
      author: 'Marcus Aurelius',
      category: 'focus',
    },
    {
      text: 'The impediment to action advances action. What stands in the way becomes the way.',
      author: 'Marcus Aurelius',
      category: 'focus',
    },
    {
      text: 'It is not because things are difficult that we do not dare; it is because we do not dare that they are difficult.',
      author: 'Seneca',
      category: 'focus',
    },
    {
      text: 'It is not that we have a short time to live, but that we waste a lot of it.',
      author: 'Seneca',
      category: 'focus',
    },
    {
      text: 'No great thing is created suddenly, any more than a bunch of grapes or a fig.',
      author: 'Epictetus',
      category: 'focus',
    },
    {
      text: 'Nothing in life is to be feared, it is only to be understood.',
      author: 'Marie Curie',
      category: 'focus',
    },
    {
      text: 'It’s not that I’m so smart, it’s just that I stay with problems longer.',
      author: 'Albert Einstein',
      category: 'focus',
    },
    {
      text: 'The only way to make sense out of change is to plunge into it, move with it, and join the dance.',
      author: 'Alan Watts',
      category: 'focus',
    },
  ];

  let category = $state<Category>('all');
  let index = $state(Math.floor(Math.random() * QUOTES.length));
  let autoRotate = $state(true);

  let pool = $derived(
    category === 'all' ? QUOTES : QUOTES.filter((q) => q.category === category),
  );

  let current = $derived(pool[index % pool.length] ?? QUOTES[0]);

  function nextQuote() {
    if (pool.length <= 1) return;
    let next = Math.floor(Math.random() * pool.length);
    if (next === index % pool.length) {
      next = (next + 1) % pool.length;
    }
    index = next;
  }

  function selectCategory(cat: Category) {
    category = cat;
    index = Math.floor(
      Math.random() *
        Math.max(1, cat === 'all' ? QUOTES.length : QUOTES.filter((q) => q.category === cat).length),
    );
  }

  onMount(() => {
    const id = window.setInterval(() => {
      if (autoRotate && !document.hidden) nextQuote();
    }, 5 * 60 * 1000);
    return () => window.clearInterval(id);
  });
</script>

<div class="quotes-wrap">
  <div class="cat-pills">
    <button type="button" class:active={category === 'all'} onclick={() => selectCategory('all')}>
      All
    </button>
    <button
      type="button"
      class:active={category === 'buddhism'}
      onclick={() => selectCategory('buddhism')}
    >
      Buddhism
    </button>
    <button type="button" class:active={category === 'yoga'} onclick={() => selectCategory('yoga')}>
      Yoga
    </button>
    <button
      type="button"
      class:active={category === 'focus'}
      onclick={() => selectCategory('focus')}
    >
      Focus
    </button>
  </div>

  <blockquote class="quote-box">
    <p class="quote-text">“{current.text}”</p>
    <footer class="quote-author">— {current.author}</footer>
  </blockquote>

  <div class="quote-footer">
    <label class="auto-toggle">
      <input type="checkbox" bind:checked={autoRotate} />
      <span>Rotate every 5 min</span>
    </label>
    <button type="button" class="glass-btn small" onclick={nextQuote} title="Next quote">
      <RefreshCw size={13} /> Next
    </button>
  </div>
</div>

<style>
  .quotes-wrap {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .cat-pills {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .cat-pills button {
    padding: 3px 9px;
    border-radius: 999px;
    font-size: 0.72rem;
    color: var(--text-secondary);
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid transparent;
    transition: all 0.15s;
  }

  .cat-pills button.active {
    background: var(--accent-soft);
    border-color: var(--accent);
    color: var(--accent-strong);
  }

  .quote-box {
    padding: 12px 14px;
    border-radius: 12px;
    background: rgba(255, 245, 235, 0.04);
    border-left: 2px solid var(--accent);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .quote-text {
    font-size: 0.92rem;
    line-height: 1.55;
    color: var(--text-primary);
    font-style: italic;
  }

  .quote-author {
    font-size: 0.76rem;
    color: var(--accent-strong);
    font-weight: 500;
    text-align: right;
  }

  .quote-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .auto-toggle {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.74rem;
    color: var(--text-muted);
    cursor: pointer;
  }

  .auto-toggle input {
    accent-color: var(--accent);
  }

  .small {
    padding: 5px 10px;
    font-size: 0.76rem;
  }
</style>
