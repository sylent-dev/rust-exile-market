// Section Limits not read, in the bug report (22u, from the code review of R4): the limits of the trade site are read from the
// headers of each of its answers. If those headers change, with Path of Exile 2 1.0 maybe, the application keeps
// the limits it knows and writes one line to the log, once per launch, so that the same line doesn't fill the
// log. The price: the report sends only the last lines of the log that fit in its address, so that after a few
// dozen searches the line is no longer among them. A state belongs to the summary, which every report sends
// whole: a sixth line, only when something couldn't be read; nothing more when all is read, as today.
// Three cases, each told once: a policy the application doesn't know (renamed), a rule it can't read, a search
// answered without any limit.
// Two leads: 1, the line tells what the trade site wrote, so that the fix can be written from the issue alone;
// 2, the line names the cases only, shorter, and what the trade site wrote is asked for in the issue (the whole
// log, with Copy the log). Lead 1 chosen by the owner on 2026-11-29, with its words "Trade site limits not read:".

// The summary as the application writes it today (0.3.0): five lines, the settings on one line that wraps.
const RL_SUMMARY = `Exile Market 0.3.1
Linux · KDE Plasma · X11
Interface: French · Items: French
League: Forbidden Rites (softcore)
Always on top: off · Close with the game: on · Hotkey: on, F4 · Pseudo totals: shown · Sellers: instant buyout and in person`;
// What the trade site wrote, for lead 1: the name of a policy, the limits of a rule then its state.
const RL_POLICY = "trade2-search-request-limit";
const RL_RULE = "Ip 5:10:60,15:60:300,30:300:1800,600:21600:3600 / 1:10,1:60,1:300,1:21600";
const RL_LINES = {
  1: { policy: `policy ${RL_POLICY}`, rule: `rule ${RL_RULE}`, none: "an answer without limits" },
  2: { policy: "unknown policy", rule: "unreadable rule", none: "an answer without limits" },
};
// The preview with the sixth line of `lead` for the cases `cases`; without a lead, the summary of today.
const rlWin = (lead, cases = []) => rpPreviewWin({
  summary: lead ? `${RL_SUMMARY}\nTrade site limits not read: ${cases.map(key => RL_LINES[lead][key]).join(" · ")}` : RL_SUMMARY,
});

SECTIONS.unshift(["Limits not read, in the bug report (22u): lead 1 chosen, a sixth line of the summary with what the trade site wrote, only when its headers changed", [
  ["Unchanged · whenever the limits are read · five lines, nothing more", rlWin()],
  ["Chosen · Lead 1 · what the trade site wrote · a policy renamed", rlWin(1, ["policy"])],
  ["Chosen · Lead 1 · the three cases at once, the longest line", rlWin(1, ["policy", "rule", "none"])],
  ["Rejected · Lead 2 · the cases named only · a policy renamed", rlWin(2, ["policy"])],
  ["Rejected · Lead 2 · the three cases at once", rlWin(2, ["policy", "rule", "none"])],
]]);
