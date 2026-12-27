<script>
    import Logo from "./Logo.svelte";

    // The API runs on port 3000 of the host that served this page
    let base = import.meta.env.VITE_API_URL || `${location.protocol}//${location.hostname}:3000/`;

    function groupByDay(items) {
        const days = {};
        items.forEach(item => {
            const date = new Date(item.pub_date);
            const day = date.toDateString();
            if (!days[day]) {
                // pub_date has no time zone, so its date part is the day of the news
                days[day] = {name: day, date: item.pub_date.slice(0, 10), items: []};
            }
            days[day].items.push(item);
        });
        return Object.values(days);
    }

    function dayLabel(day) {
        const today = new Date().toDateString();
        const yesterday = new Date(Date.now() - 86400000).toDateString();
        if (day === today) return "Today";
        if (day === yesterday) return "Yesterday";
        return day;
    }

    async function getItems() {
        const res  = await fetch(base + 'news');
        const data = await res.json();
        return groupByDay(data);
    }

    // dates that have narrated news
    async function getAudio() {
        const res = await fetch(base + 'audio');
        return res.ok ? await res.json() : [];
    }

    const audio = getAudio().catch(() => []);

    const data = getItems();

</script>

<header class="container">
    <hgroup>
        <h1 class="brand"><Logo/> News</h1>
        <p>Not every news story is worth reading.</p>
    </hgroup>
</header>

<main class="container">
    {#await data}
        <p aria-busy="true">Loading...</p>
    {:then data }

        {#each data as day }
        <section>
            <h2>{dayLabel(day.name)}</h2>

            {#await audio then audio}
                {#if audio.includes(day.date)}
                    <audio controls preload="none" src="{base}audio/{day.date}" width="100%"></audio>
                {/if}
            {/await}

            {#each day.items as item}
                <article>
                    <header>
                        <details open>
                            <summary>{item.title}</summary>
                            <p class="content">{item.content}</p>
                        </details>
                    </header>
                    <footer>
                        <small>
                            {#each item.sources as source}
                                <a href="{source}" target="_blank">{new URL(source).host.split('.').reverse()[1]}</a>
                            {/each}
                            &middot; {new Date(item.pub_date).toUTCString()}
                        </small>
                    </footer>
                </article>
            {:else}
                <p class="msg">No news for {day.name}</p>
            {/each}
        </section>
        {/each}

    {/await}

</main>

<style>
    h1.brand {
        display: flex;
        align-items: center;
        gap: 0.35em;
    }

    audio {
        width: 100%;
        margin-bottom: var(--pico-spacing);
    }
</style>
