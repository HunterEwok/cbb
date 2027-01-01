// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"encoding/xml"
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"runtime/debug"
	"sort"
	"strings"
	"sync"
	"time"
)

// Report collects the cases of one run, prints each as it ends, and writes
// JUnit XML for GitHub's test summary and a plain text copy.
type Report struct {
	suite string
	out   io.Writer
	debug bool
	start time.Time

	mu      sync.Mutex
	cases   []Case
	metrics []Metric // what the load cases measured (trend.go)
	prefix  string   // put before each case's name, as "all" and -repeat do
	failed  func(name string)
}

// Case is one test case's result.
type Case struct {
	Name     string
	Duration time.Duration
	Skipped  string // why, when the case did not run
	Busy     string // why, when it ran and measured nothing: the computer was too busy
	Failure  string // the user-facing reason, empty when it passed
	Details  string // the commands' output behind a failure
}

func NewReport(suite string, out io.Writer, debug bool) *Report {
	return &Report{suite: suite, out: out, debug: debug, start: time.Now()}
}

// onFailure has f look at what a case that failed left behind, before the next
// one begins; f gets the name of the case.
func (r *Report) onFailure(f func(name string)) { r.failed = f }

// Case runs one case and records it, for a caller that goes on whatever
// the outcome: the report holds the failure. f returns nil when the case
// passed.
func (r *Report) Case(name string, f func() error) { _ = r.run(name, f) }

// Do runs one case, records it and returns its error, for a caller whose
// next steps depend on it.
func (r *Report) Do(name string, f func() error) error { return r.run(name, f) }

func (r *Report) run(name string, f func() error) error {
	start := time.Now()
	err := caught(f)
	c := Case{Name: name, Duration: time.Since(start)}
	var skip skipError
	var busy busyError
	if errors.As(err, &skip) {
		c.Skipped = string(skip)
	} else if errors.As(err, &busy) {
		c.Busy = string(busy)
	} else if err != nil {
		c.Failure = err.Error()
		var re interface{ Details() string }
		if errors.As(err, &re) {
			c.Details = re.Details()
		}
	}
	r.add(c)
	if c.Failure != "" && r.failed != nil {
		r.failed(name)
	}
	return err
}

// caught runs f and returns a panic in it as its error: a mistake of the
// bench fails the case, and the run goes on and cleans up after itself.
func caught(f func() error) (err error) {
	defer func() {
		if p := recover(); p != nil {
			err = &panicError{said: p, stack: string(debug.Stack())}
		}
	}()
	return f()
}

type panicError struct {
	said  any
	stack string
}

func (e *panicError) Error() string   { return fmt.Sprintf("the bench itself broke: %v", e.said) }
func (e *panicError) Details() string { return e.stack }

// Whole runs a scenario of many cases. Only when it breaks between them does
// it add a case of its own.
func (r *Report) Whole(name string, run func()) {
	if err := caught(func() error { run(); return nil }); err != nil {
		r.Case(name+"/whole", func() error { return err })
	}
}

// Skipped is an error for Do: the case could not run, for the reason why,
// and is reported as skipped, not failed.
func Skipped(why string) error { return skipError(why) }

type skipError string

func (e skipError) Error() string { return string(e) }

// NotMeasured is an error for Do: the case ran, and its number says nothing of
// cbb, since the computer held the devices up meanwhile, as why tells. It did
// not fail and did not pass, and the run is not a good one.
func NotMeasured(why string) error { return busyError(why) }

type busyError string

func (e busyError) Error() string { return "not measured, the server is busy: " + string(e) }

// Skip records a case that did not run.
func (r *Report) Skip(name, why string) { r.add(Case{Name: name, Skipped: why}) }

// Note prints what a case found, beside its result, for the run's log.
func (r *Report) Note(name, text string) {
	r.mu.Lock()
	defer r.mu.Unlock()
	_, _ = fmt.Fprintf(r.out, "NOTE %s%s: %s\n", r.prefix, name, text)
}

// Progress prints that scenario i of n begins, how long the run took so far and
// how many cases failed, for whoever waits for the end of a long one.
func (r *Report) Progress(i, n int, name string) {
	failed := r.Failed()
	r.mu.Lock()
	defer r.mu.Unlock()
	_, _ = fmt.Fprintf(r.out, "---- %s%d of %d: %s, after %s, %d of %d cases failed\n",
		r.prefix, i, n, name, time.Since(r.start).Round(time.Second), failed, len(r.cases))
}

// within puts prefix before the names of the cases recorded until the next
// call; "" ends it.
func (r *Report) within(prefix string) {
	r.mu.Lock()
	defer r.mu.Unlock()
	r.prefix = prefix
}

func (r *Report) add(c Case) {
	r.mu.Lock()
	defer r.mu.Unlock()
	c.Name = r.prefix + c.Name
	r.cases = append(r.cases, c)
	switch {
	case c.Skipped != "":
		_, _ = fmt.Fprintf(r.out, "SKIP %s: %s\n", c.Name, c.Skipped)
	case c.Busy != "":
		_, _ = fmt.Fprintf(r.out, "BUSY %s (%.1fs): %s\n", c.Name, c.Duration.Seconds(), busyError(c.Busy))
	case c.Failure != "":
		_, _ = fmt.Fprintf(r.out, "FAIL %s (%.1fs): %s\n", c.Name, c.Duration.Seconds(), c.Failure)
		if r.debug && c.Details != "" {
			_, _ = fmt.Fprintf(r.out, "     %s\n", strings.ReplaceAll(strings.TrimSpace(c.Details), "\n", "\n     "))
		}
	default:
		_, _ = fmt.Fprintf(r.out, "PASS %s (%.1fs)\n", c.Name, c.Duration.Seconds())
	}
}

// Failed counts the failed cases.
func (r *Report) Failed() int { return r.count(func(c Case) bool { return c.Failure != "" }) }

// Unmeasured counts the cases that measured nothing (NotMeasured).
func (r *Report) Unmeasured() int { return r.count(func(c Case) bool { return c.Busy != "" }) }

func (r *Report) count(is func(Case) bool) int {
	r.mu.Lock()
	defer r.mu.Unlock()
	n := 0
	for _, c := range r.cases {
		if is(c) {
			n++
		}
	}
	return n
}

type junitSuites struct {
	XMLName xml.Name   `xml:"testsuites"`
	Suites  []junitRun `xml:"testsuite"`
}

type junitRun struct {
	Name     string      `xml:"name,attr"`
	Tests    int         `xml:"tests,attr"`
	Failures int         `xml:"failures,attr"`
	Errors   int         `xml:"errors,attr"`
	Skipped  int         `xml:"skipped,attr"`
	Time     float64     `xml:"time,attr"`
	Cases    []junitCase `xml:"testcase"`
}

type junitCase struct {
	Name    string        `xml:"name,attr"`
	Class   string        `xml:"classname,attr"`
	Time    float64       `xml:"time,attr"`
	Failure *junitFailure `xml:"failure,omitempty"`
	Error   *junitFailure `xml:"error,omitempty"`
	Skipped *junitFailure `xml:"skipped,omitempty"`
}

type junitFailure struct {
	Message string `xml:"message,attr"`
	Text    string `xml:",chardata"`
}

// Write writes report.xml and report.txt into dir.
func (r *Report) Write(dir string) error {
	r.mu.Lock()
	defer r.mu.Unlock()
	if err := os.MkdirAll(dir, 0o700); err != nil {
		return err
	}
	run := junitRun{Name: "bench/" + r.suite, Tests: len(r.cases), Time: time.Since(r.start).Seconds()}
	var txt strings.Builder
	fmt.Fprintf(&txt, "bench %s, %s\n\n", r.suite, r.start.UTC().Format(time.RFC3339))
	for _, c := range r.cases {
		jc := junitCase{Name: c.Name, Class: "bench." + r.suite, Time: c.Duration.Seconds()}
		switch {
		case c.Skipped != "":
			run.Skipped++
			jc.Skipped = &junitFailure{Message: c.Skipped}
			fmt.Fprintf(&txt, "SKIP %s: %s\n", c.Name, c.Skipped)
		case c.Busy != "":
			run.Errors++ // JUnit's word for a case that came to no result
			jc.Error = &junitFailure{Message: busyError(c.Busy).Error()}
			fmt.Fprintf(&txt, "BUSY %s: %s\n", c.Name, busyError(c.Busy))
		case c.Failure != "":
			run.Failures++
			jc.Failure = &junitFailure{Message: c.Failure, Text: c.Details}
			fmt.Fprintf(&txt, "FAIL %s: %s\n%s\n", c.Name, c.Failure, c.Details)
		default:
			fmt.Fprintf(&txt, "PASS %s (%.1fs)\n", c.Name, c.Duration.Seconds())
		}
		run.Cases = append(run.Cases, jc)
	}
	b, err := xml.MarshalIndent(junitSuites{Suites: []junitRun{run}}, "", "  ")
	if err != nil {
		return err
	}
	if err := os.WriteFile(filepath.Join(dir, "report.xml"), append([]byte(xml.Header), b...), 0o600); err != nil {
		return err
	}
	if err := os.WriteFile(filepath.Join(dir, "report.txt"), []byte(txt.String()), 0o600); err != nil {
		return err
	}
	if len(r.metrics) == 0 {
		return nil
	}
	ms := append([]Metric(nil), r.metrics...)
	sort.Slice(ms, func(i, j int) bool { return ms[i].Name < ms[j].Name })
	return writeMetrics(dir, ms)
}
