<script lang="ts">
    import { page } from '$app/state';
</script>

<div class="wip">
    <h1>Ainda não implementado</h1>
    <p>A página <code>{page.url.pathname}</code> está em construção.</p>
    <a href="/">Voltar para o início</a>
</div>

<style>
    .wip {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        gap: 1rem;
        min-height: 100%;
        text-align: center;
        color: var(--silver);
    }

    h1 {
        margin: 0;
        font-size: 2rem;
    }

    p {
        margin: 0;
        opacity: 0.75;
    }

    a {
        padding: 0.5rem 1.25rem;
        border: 1px solid var(--crimson);
        border-radius: 4px;
        color: inherit;
        text-decoration: none;
    }

    a:hover {
        background: var(--crimson);
    }
</style>