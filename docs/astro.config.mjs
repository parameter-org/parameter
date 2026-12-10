// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

// https://astro.build/config
export default defineConfig({
	integrations: [
		starlight({
			title: 'Parameter',
			description: 'A desktop tutor that reads a course folder, asks the next question, and spaces the reviews.',
			sidebar: [
				{ label: 'Overview', link: '/' },
				{
					label: 'Courses',
					items: [
						{ slug: 'course/first-course' },
						{ slug: 'course/cli' },
						{ slug: 'course/layout' },
						{ slug: 'course/topics-and-questions' },
						{ slug: 'course/components' },
						{ slug: 'course/checking' },
						{ slug: 'course/workspaces' },
						{ slug: 'course/builder' },
					],
				},
				{
					label: 'Studying',
					items: [
						{ slug: 'study/using' },
						{ slug: 'study/scheduling' },
						{ slug: 'study/attempts' },
						{ slug: 'study/app' },
					],
				},
				{ slug: 'limits' },
			],
		}),
	],
});
