import { Markdown } from '@comark/vue';
import { parseMarkdown } from '@comark/vue/parse';
import { describe, expect, it } from 'vitest';
import { createSSRApp, h, Suspense } from 'vue';
import { renderToString } from 'vue/server-renderer';

import { chatMarkdownPlugins, chatStreamEffects } from './chat-markdown';

const render = async (markdown: string) =>
  JSON.stringify(
    (await parseMarkdown(markdown, { plugins: chatMarkdownPlugins })).nodes,
  );

describe('chat markdown sanitising', () => {
  it('drops event-handler attributes from raw HTML', async () => {
    const out = await render('hi <img src="x" onerror="alert(1)">');
    expect(out).not.toContain('onerror');
    expect(out).not.toContain('alert(1)');
  });

  it('removes script and iframe tags', async () => {
    const out = await render(
      '<script>alert(1)</script><iframe src="https://evil.example"></iframe>',
    );
    expect(out).not.toContain('script');
    expect(out).not.toContain('iframe');
  });

  it('drops javascript: links but keeps normal markdown', async () => {
    const out = await render(
      '<a href="javascript:alert(1)">x</a> and **bold** [b](https://ok.example)',
    );
    expect(out).not.toContain('javascript:');
    expect(out).toContain('strong');
    expect(out).toContain('https://ok.example');
  });
});

const renderReply = (streaming: boolean) =>
  renderToString(
    createSSRApp({
      render: () =>
        h(Suspense, null, {
          default: () =>
            h(Markdown, {
              value: 'The map shows **Zurich**.',
              plugins: chatMarkdownPlugins,
              effects: chatStreamEffects,
              streaming,
            }),
        }),
    }),
  );

describe('chat reply caret', () => {
  // The caret is a pulsing span that comark appends after the last text.
  it('shows a caret while the reply streams', async () => {
    const html = await renderReply(true);
    expect(html).toContain('<strong>Zurich</strong>');
    expect(html).toContain('comark-pulse');
  });

  it('shows no caret when the reply is complete', async () => {
    const html = await renderReply(false);
    expect(html).toContain('<strong>Zurich</strong>');
    expect(html).not.toContain('comark-pulse');
  });
});
