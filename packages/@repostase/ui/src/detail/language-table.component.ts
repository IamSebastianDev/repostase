import { html } from '@grainular/nord';
import { formatCount } from '../shared/format-count.js';
import type { DetailLanguage } from './repo-detail.js';

const counted = (value: number | null) => (value === null ? '–' : formatCount(value));

/** The lines of a repository by language and kind, with each language's share. */
export const LanguageTable = (languages: readonly DetailLanguage[]) => {
  const total = languages.reduce((sum, language) => sum + language.lines, 0);

  return html`
    <table class="detail-table">
      <thead>
        <tr>
          <th>Language</th>
          <th class="number">Files</th>
          <th class="number">Code</th>
          <th class="number">Comments</th>
          <th class="number">Blank</th>
          <th>Share of code</th>
        </tr>
      </thead>
      <tbody>
        ${languages.map(({ name, files, lines, comments, blanks }) => {
          const share = (lines / Math.max(total, 1)) * 100;

          return html`<tr data-language="${name}">
            <td>${name}</td>
            <td class="number">${formatCount(files)}</td>
            <td class="number">${formatCount(lines)}</td>
            <td class="number">${counted(comments)}</td>
            <td class="number">${counted(blanks)}</td>
            <td class="share">
              <span class="track"><span style="width: ${share}%"></span></span>
              <span class="number">${share.toFixed(1)}%</span>
            </td>
          </tr>`;
        })}
      </tbody>
    </table>
  `;
};
