# 0008 Signals: how the AI enters the screens of others

**State:** approved with the part it belongs to (`approvals.md`), 2026-12-23. **Rules:** NTE. **Date:** 2026-12-23. Six separate investigations: data tools, general
software, official guides, science, technology, and the screens of Ceyx, Mergus and `ornis`.

## Decision

A small sign beside the name of the thing, a note on touching, a panel on asking, and a fixed counter. The
host draws; Nucifraga gives only data. What speaks by itself is calculated; the AI writes when asked.

## What it rests on

| Finding | Source | Strength |
|---|---|---|
| Mark, short note and panel is the form that recurs. What appears by itself is almost always statistics; generated text waits for a click | Documentation of about 20 products: [Datadog](https://docs.datadoghq.com/dashboards/graph_insights/investigate_anomalies.md), [Power BI](https://learn.microsoft.com/en-us/power-bi/create-reports/insights), [Mixpanel](https://docs.mixpanel.com/docs/root-cause-analysis.md) | Good: official documentation; not seen in use |
| An assistant that floated over the content now can be fixed at the edge or moved to the menu, by demand of its users | [Microsoft 365](https://techcommunity.microsoft.com/blog/microsoft365insiderblog/shaping-copilot-across-word-excel-and-powerpoint/4521706) | Medium |
| In a test with 107 associations, nobody related the little stars to AI | [NN/g](https://www.nngroup.com/articles/ai-sparkles-icon-problem/) | Medium |
| Help between tasks was used 52 % of the time; after a rejected change, dismissed 62 % | [15 developers](https://arxiv.org/abs/2601.10253), abstract read | Weak: few, and not dashboards |
| Help not asked for may be felt as a threat and lower its use | [761 and 571 persons](https://arxiv.org/abs/2509.09309), abstract read | Medium: imagined situations |
| Fixed signs of color or shape are missed away from the eye: from 6 % near to 25 % far, with color | [Bartram 2001](http://interruptions.net/literature/Bartram-Interact01.pdf) | Weak: 12 students |
| What a title says is remembered more than what its chart shows | [Kong 2019](https://doi.org/10.1145/3290605.3300576) | Medium |
| Exploring without correcting, more than 60 % of what people believed to discover was false | [Zgraggen 2018](https://hdl.handle.net/1721.1/137892), [article](http://emanuelzgraggen.com/assets/pdf/risk.pdf) | Medium: 28 persons, invented data |
| A check with more than 10 % of answers "not useful" is turned off until it improves | [Google, CACM 2018](https://6826.csail.mit.edu/2020/papers/google-analysis-cacm.pdf) | Practice of a company, with programmers |
| The label of AI goes once per zone | [GitLab](https://design.gitlab.com/patterns/ai-human-interaction/) | Recommendation |
| Whoever talks with an AI has to know it, since 2026-08-02 | [EU AI Act, art. 50](https://artificialintelligenceact.eu/article/50/) | Law in the EU |
| No standard defines small signs on the screen of another application | [A2UI](https://a2ui.org/specification/v1.0-a2ui/) and MCP Apps are for whole surfaces | Good, not exhaustive |
| Where the owner draws and the guest marks, only data are sent | [Grafana](https://grafana.com/docs/grafana/latest/developers/http_api/annotations/) | Good precedent |

Borrowed: target, body and reason from the [W3C annotations](https://www.w3.org/TR/annotation-model/);
versioned catalog from A2UI; accessibility from [WCAG 2.2](https://www.w3.org/TR/WCAG22/) (1.4.1, 1.4.11,
1.4.13, 2.5.8, 4.1.3).

## What it changed of the first design

| Before | Now | Why |
|---|---|---|
| A dot with a ring; square and diamonds by certainty | One sign of its own; certainty in words | In Ceyx the dot is "has filters", the ring is focus, and forms identify series |
| Only discreet signs | With a fixed counter | The discreet is missed |
| Its own rule for "late" always | That of Mergus, if there is one | Two rules would contradict each other on one screen |
| Repeated notices of certificates, few rows, duration | Removed | The modules already give them |
| A line at the top with incomplete data | Removed | It would compete with three bands of Ceyx and move the content |
| Buttons on approaching | Text on approaching; buttons on touching | The tooltip of Ceyx never has acts |
| Notes with no moment | Tied to filters, date and version | No product documents telling that a note became old |

## Still unknown

Whether the discreet sign is enough for business persons: NTE-6.4 measures it. Whether a text exported from
the panel needs the mark of article 50(2): that article applies since 2026-08-02, so a lawyer has to answer it
before anyone in the EU uses it.
