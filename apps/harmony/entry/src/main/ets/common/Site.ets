// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The pages of cbb.tools in the app's language, and the browser.

import { common } from '@kit.AbilityKit';
import { i18n } from '@kit.LocalizationKit';
import { Errors, Failure } from '../core/Errors';
import { t } from '../core/Text';

const SITE: string = 'https://cbb.tools';
// The languages of the site.
const LANGUAGES: string[] = ['en', 'ar', 'es', 'he', 'hi', 'ru', 'sw', 'zh'];

export const SOURCE: string = 'https://github.com/HunterEwok/cbb';

// The language of the site, and of everything else that the project writes, for a
// phone in this language: English where there is none of its own.
export function siteLanguage(language: string): string {
  const first = language.split('-')[0];
  const mine = first === 'iw' ? 'he' : first;
  return LANGUAGES.includes(mine) ? mine : 'en';
}

// The address of a page of the site in the app's language.
export function sitePage(page: string, language: string = i18n.System.getAppPreferredLanguage()): string {
  return `${SITE}/${siteLanguage(language)}/${page}`;
}

// Opens an address in the browser; the failure when the phone did not.
export async function openSite(context: common.UIAbilityContext, url: string): Promise<Failure | undefined> {
  try {
    await context.openLink(url);
    return undefined;
  } catch (e) {
    return Errors.unexpected(t('error_generic'), e as Object);
  }
}
