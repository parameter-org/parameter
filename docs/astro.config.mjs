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
					label: 'Writing a course',
					items: [
						{ slug: 'course/first-course' },
						{ slug: 'course/cli' },
						{ slug: 'course/writing' },
						{ slug: 'course/components' },
						{ slug: 'course/workspaces' },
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
