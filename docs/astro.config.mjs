// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

// https://astro.build/config
export default defineConfig({
	integrations: [
		starlight({
			title: 'Anneal',
			description: 'The course folder, the attempt log, and the app that replays them.',
			sidebar: [
				{ label: 'Overview', link: '/' },
				{
					label: 'Protocol',
					items: [
						{ slug: 'protocol' },
						{ slug: 'protocol/graph' },
						{ slug: 'protocol/attempts' },
						{ slug: 'protocol/app' },
					],
				},
				{
					label: 'Design',
					items: [{ slug: 'design/builder' }, { slug: 'design/scheduler' }, { slug: 'design/open' }],
				},
			],
		}),
	],
});
