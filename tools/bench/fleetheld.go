// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"fmt"
	"slices"
	"strconv"
	"strings"
	"time"
)

// Whether the computer held the fleet's devices up while a case measured how
// fast cbb is. Beside cbb, in the same container with the same share of the
// processors, a beat does what every copy does too: it writes a few bytes, has
// the disk keep them, and sleeps. A beat that comes late was held up by the
// computer, and so was cbb in those moments: what a case measured then is the
// computer, not cbb.

const (
	beatEvery = 100 * time.Millisecond
	// A beat this late was held up. A container with a quarter of a core runs in
	// every tenth of a second, however much its cbb takes, so cbb alone does not
	// hold the beat up this long.
	beatLate = 300 * time.Millisecond
	beatFile = "/tmp/cbbbench-beat"
)

// beatScript writes the time of each beat, in nanoseconds, to beatFile.
var beatScript = fmt.Sprintf(`exec >%[1]s; while :; do echo x >%[1]s.kept; sync %[1]s.kept; date +%%s%%N; sleep %.1[2]f; done`,
	beatFile, beatEvery.Seconds())

// beat starts the beat on ds; held ends it and returns when it was late on one
// of them.
func beat(ctx context.Context, ds ...*Device) (held func() ([]span, error), err error) {
	end := func() {
		for _, d := range ds {
			_, _ = Run(context.WithoutCancel(ctx), d, "pkill -f "+beatFile+" || true", "")
		}
	}
	for _, d := range ds {
		if _, err := docker(ctx, "exec", "-d", d.Container, "sh", "-c", beatScript); err != nil {
			end()
			return nil, err
		}
	}
	return func() ([]span, error) {
		defer end()
		var all []span
		for _, d := range ds {
			out, err := Run(ctx, d, "cat "+beatFile+"; date +%s%N", "")
			if err != nil {
				return nil, err
			}
			all = append(all, heldUp(out)...)
		}
		return all, nil
	}, nil
}

// span is a time on the computer's clock, in nanoseconds.
type span struct{ from, to int64 }

// heldUp is when the beats of out, one time to a line, were late: from when the
// next was due to when it came.
func heldUp(out string) []span {
	var spans []span
	last := int64(0)
	for l := range strings.Lines(out) {
		at, err := strconv.ParseInt(strings.TrimSpace(l), 10, 64)
		if err != nil {
			continue
		}
		if last > 0 && at-last >= int64(beatLate) {
			spans = append(spans, span{last + int64(beatEvery), at})
		}
		last = at
	}
	return spans
}

// heldIn is how long the spans last within s, each moment counted once.
func heldIn(spans []span, s span) time.Duration {
	spans = slices.Clone(spans)
	slices.SortFunc(spans, func(a, b span) int { return int(min(1, max(-1, a.from-b.from))) })
	var sum, done int64 = 0, s.from
	for _, h := range spans {
		from, to := max(h.from, done), min(h.to, s.to)
		if to > from {
			sum += to - from
			done = to
		}
	}
	return time.Duration(sum)
}

// trip is one copy: when it was made and when it was seen on the other device,
// 0 when it never was.
type trip struct{ made, seen int64 }

// tripTimes returns the p95 of the trips, in the order they were made, and why
// they do not count: some were over limit, or not seen, only since the computer
// held the devices up. A trip that is over the limit without that time too is
// cbb's own, and then they count. An error is a copy that never came although
// nothing held it up.
//
// A copy that was not seen had its place taken by a later one. When that one was
// seen, this one would have been too, so it took no longer than until then, or
// until end, when the bench last looked, if none was. The same limit holds for
// that time, whatever the limit is and however often copies are made.
func tripTimes(trips []trip, held []span, end int64, limit time.Duration) (p95 time.Duration, busy string, err error) {
	took, own := make([]time.Duration, len(trips)), make([]time.Duration, len(trips))
	var most time.Duration
	missing, later := 0, end
	for i, t := range slices.Backward(trips) {
		if t.seen == 0 {
			missing++
		} else {
			later = t.seen
		}
		h := heldIn(held, span{t.made, later})
		if t.seen == 0 && h == 0 {
			return 0, "", fmt.Errorf("copy %d of %d never arrived", i+1, len(trips))
		}
		most = max(most, h)
		took[i] = time.Duration(later - t.made)
		own[i] = took[i] - h
	}
	p95 = percentile(took, 95)
	switch {
	case percentile(own, 95) > limit:
		return p95, "", nil
	case missing > 0:
		return p95, fmt.Sprintf("the computer held the devices up for %s while a copy was on its way, and %d of %d were not seen before the next", most.Round(time.Millisecond), missing, len(trips)), nil
	case p95 > limit:
		return p95, fmt.Sprintf("a copy took %s, and the computer held the devices up for %s of that", p95.Round(time.Millisecond), most.Round(time.Millisecond)), nil
	}
	return p95, "", nil
}

// tries is how often a case measures again what does not count.
const tries = 3

// measured has one measure until it counts, at most tries times; each returns
// the p95, or why it does not count. Then the case measured nothing. A number
// that counts is never measured again, however bad it is.
func measured(one func() (p95 time.Duration, busy string, err error), note func(string)) (time.Duration, error) {
	var busy string
	for i := 1; i <= tries; i++ {
		var p95 time.Duration
		var err error
		if p95, busy, err = one(); err != nil || busy == "" {
			return p95, err
		}
		note(fmt.Sprintf("measurement %d of at most %d does not count: %s", i, tries, busy))
	}
	return 0, NotMeasured(fmt.Sprintf("none of %d measurements counts; in the last %s", tries, busy))
}
