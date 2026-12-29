import { ArrowUpRight } from 'lucide-react';
import { REPO_URL } from '../data/content';

const SUPPORT_CARDS = [
  {
    index: '01',
    tag: 'FEATURE REQUEST',
    title: 'Tell Us What You Want',
    description:
      'Missing a toggle, lighting effect, or laptop model? Suggest a feature directly on GitHub.',
    cta: 'Request Feature',
    href: `${REPO_URL}/issues/new?template=feature_request.yml`,
  },
  {
    index: '02',
    tag: 'BUG REPORT',
    title: 'Report a Bug',
    description:
      'Something not working on your Lenovo model? Share your Diagnostics JSON so we can fix it fast.',
    cta: 'Report Bug',
    href: `${REPO_URL}/issues/new?template=bug_report.yml`,
  },
  {
    index: '03',
    tag: 'COMMUNITY',
    title: 'Questions & Support',
    description:
      'Browse known model tips, check open issues, or ask a question about setup and compatibility.',
    cta: 'Open Issues',
    href: `${REPO_URL}/issues`,
  },
];

export function Support() {
  return (
    <section
      id="support"
      className="relative border-b border-[#EAE6DC]/12 bg-[#121211] py-16 sm:py-24"
    >
      <div className="mx-auto max-w-[1440px] px-4 sm:px-8 lg:px-12">
        <div className="mb-10 flex flex-wrap items-end justify-between gap-4 border-b border-[#EAE6DC]/12 pb-6">
          <div>
            <span className="font-mono-tech text-[9.5px] uppercase tracking-[0.22em] text-[#847F76]">
              FEEDBACK · MODEL REQUESTS · HELP
            </span>
            <h2 className="mt-2 font-display text-4xl uppercase leading-none text-[#EAE6DC] sm:text-5xl">
              Support
            </h2>
          </div>

          <p className="max-w-md font-mono-tech text-[11px] leading-[1.7] text-[#847F76]">
            Built with feedback from Lenovo users. Let us know what feature or model support you
            want next.
          </p>
        </div>

        <div className="grid grid-cols-1 gap-6 md:grid-cols-3">
          {SUPPORT_CARDS.map((card) => (
            <a
              key={card.index}
              href={card.href}
              target="_blank"
              rel="noopener noreferrer"
              className="surface-card group flex flex-col justify-between p-6 sm:p-7"
            >
              <div>
                <div className="flex items-center justify-between font-mono-tech text-[9.5px] uppercase tracking-[0.18em] text-[#847F76]">
                  <span>
                    {card.index} · {card.tag}
                  </span>
                  <ArrowUpRight className="h-3.5 w-3.5 text-[#EAE6DC]/70 transition-transform duration-200 group-hover:-translate-y-0.5 group-hover:translate-x-0.5 group-hover:text-[#EAE6DC]" />
                </div>

                <h3 className="mt-5 font-mono-tech text-[12px] font-medium uppercase tracking-[0.14em] text-[#EAE6DC]">
                  {card.title}
                </h3>

                <p className="mt-3 font-mono-tech text-[10.5px] leading-[1.7] text-[#847F76]">
                  {card.description}
                </p>
              </div>

              <div className="mt-7 inline-flex items-center gap-1.5 font-mono-tech text-[10px] uppercase tracking-[0.18em] text-[#EAE6DC]">
                <span>{card.cta}</span>
                <ArrowUpRight className="h-3 w-3 opacity-70 transition-transform duration-200 group-hover:translate-x-0.5" />
              </div>
            </a>
          ))}
        </div>
      </div>
    </section>
  );
}
