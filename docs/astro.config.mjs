// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

// https://astro.build/config
export default defineConfig({
	integrations: [
		starlight({
			title: 'Anneal',
			description: 'A desktop tutor that reads a course folder, asks the next question, and spaces the reviews.',
			sidebar: [
				{ label: 'Start', items: [{ label: 'Overview', link: '/' }, { slug: 'start/first-course' }] },
				{
					label: 'Writing a course',
					items: [
						{ slug: 'course/layout' },
						{ slug: 'course/topics-and-questions' },
						{ slug: 'course/components' },
						{ slug: 'course/checking' },
					],
				},
				{ label: 'Using the app', items: [{ slug: 'app/using' }] },
				{
					label: 'How it works',
					items: [
						{ slug: 'reference/scheduling' },
						{ slug: 'reference/attempts' },
						{ slug: 'reference/builder' },
						{ slug: 'reference/app' },
						{ slug: 'reference/limits' },
					],
				},
			],
		}),
	],
});
