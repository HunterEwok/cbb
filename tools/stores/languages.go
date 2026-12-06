// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import "fmt"

// language is one language the app ships, with each store's code for it;
// "" where the store has none. The Android pages' folders are named by
// Google Play's codes (as F-Droid reads them too), the App Store's by
// Apple's, and the HarmonyOS app's by AppGallery's. A store gets a language
// by this table, never by passing a folder's name through.
type language struct {
	name       string
	play       string // Google Play: the edits' listings' language
	appstore   string // App Store Connect: a localization's locale
	appgallery string // AppGallery Connect: lang
	rustore    bool   // RuStore's card is in Russian only
}

var languages = []language{
	{name: "English", play: "en-US", appstore: "en-US", appgallery: "en-US"},
	{name: "Russian", play: "ru-RU", appstore: "ru", appgallery: "ru-RU", rustore: true},
	{name: "Chinese (Simplified)", play: "zh-CN", appstore: "zh-Hans", appgallery: "zh-CN"},
	{name: "Spanish", play: "es-ES", appstore: "es-ES", appgallery: "es-ES"},
	{name: "Arabic", play: "ar", appstore: "ar-SA", appgallery: "ar"},
	{name: "Swahili", play: "sw"},                                        // neither Apple nor AppGallery has it
	{name: "Hebrew", play: "iw-IL", appstore: "he", appgallery: "he_IL"}, // Google keeps the old code iw
	{name: "Hindi", play: "hi-IN", appstore: "hi", appgallery: "hi-IN"},
}

// byPlay finds the language of an Android pages' folder.
func byPlay(code string) (language, error) {
	for _, l := range languages {
		if l.play == code {
			return l, nil
		}
	}
	return language{}, fmt.Errorf("%s is no language of the app (the Android pages' folders are named by Google Play's codes)", code)
}

// byAppStore finds the language of an App Store pages' folder.
func byAppStore(code string) (language, error) {
	for _, l := range languages {
		if l.appstore != "" && l.appstore == code {
			return l, nil
		}
	}
	return language{}, fmt.Errorf("%s is no language of the app (the App Store pages' folders are named by Apple's codes)", code)
}

// byAppGallery finds the language of a HarmonyOS pages' folder.
func byAppGallery(code string) (language, error) {
	for _, l := range languages {
		if l.appgallery != "" && l.appgallery == code {
			return l, nil
		}
	}
	return language{}, fmt.Errorf("%s is no language of the app (the HarmonyOS pages' folders are named by AppGallery's codes)", code)
}

// notTaken logs a page a store has no language for, by name.
func notTaken(store string, l language) {
	fmt.Printf("%s has no %s: its page is not sent there\n", store, l.name)
}
