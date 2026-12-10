// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

// https://astro.build/config
export default defineConfig({
	integrations: [
		starlight({
			title: 'Parameter',
			// The butterfly curve, written by brand/butterfly.mjs.
			logo: { light: './src/assets/logo-light.svg', dark: './src/assets/logo-dark.svg' },
			favicon: '/favicon.svg',
			head: [
				{ tag: 'link', attrs: { rel: 'icon', href: '/favicon.ico', sizes: '48x48' } },
				{ tag: 'link', attrs: { rel: 'apple-touch-icon', href: '/apple-touch-icon.png' } },
			],
			customCss: [
				'@fontsource-variable/source-serif-4',
				'@fontsource-variable/source-sans-3',
				'./src/styles/parameter.css',
			],
			expressiveCode: {
				// Monochrome code on the docs' own paper. The colours are src/tokens.css's
				// sheet, line, and ink, written out because Expressive Code works with
				// plain colours.
				themes: ['min-dark', 'min-light'],
				styleOverrides: {
					borderRadius: '6px',
					borderColor: ({ theme }) => (theme.type === 'dark' ? '#3a3935' : '#d8d6d0'),
					codeBackground: ({ theme }) => (theme.type === 'dark' ? '#201f1d' : '#eeede8'),
					codeFontFamily: 'ui-monospace, "SF Mono", Menlo, monospace',
					codeFontSize: '0.9rem',
					uiFontFamily: '"Source Sans 3 Variable", "Avenir Next", "Segoe UI", sans-serif',
					frames: {
						shadowColor: 'transparent',
						editorTabBarBackground: ({ theme }) => (theme.type === 'dark' ? '#201f1d' : '#eeede8'),
						editorActiveTabBackground: ({ theme }) => (theme.type === 'dark' ? '#201f1d' : '#eeede8'),
						terminalTitlebarBackground: ({ theme }) => (theme.type === 'dark' ? '#201f1d' : '#eeede8'),
						terminalBackground: ({ theme }) => (theme.type === 'dark' ? '#201f1d' : '#eeede8'),
					},
				},
			},
			description: 'A desktop tutor that reads a course folder, asks the next question, and spaces the reviews.',
			sidebar: [
				{ label: 'Overview', link: '/' },
				{
					label: 'Writing a course',
					items: [
						{ slug: 'course/first-course' },
						{ slug: 'course/cli' },
						{ slug: 'course/writing' },
						{ slug: 'course/components' },
						{ slug: 'course/checking' },
						{ slug: 'course/builder' },
					],
				},
				{
					label: 'Studying',
					items: [{ slug: 'study/using' }, { slug: 'study/scheduling' }, { slug: 'study/app' }],
				},
				{
					label: 'Specifications',
					items: [
						{ slug: 'spec' },
						{ slug: 'spec/course-format' },
						{ slug: 'spec/player-api' },
						{ slug: 'spec/attempt-log' },
					],
				},
				{ slug: 'limits' },
			],
		}),
	],
});
