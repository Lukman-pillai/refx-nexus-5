<h1 align="center">Refx Nexus 5 - Policy Routing and Failover Console on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-3fb950?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Refx Nexus 5, multi-site routing, policy failover, Windows traffic monitor, WAN failover</i></p>

<p align="center"><img src="./assets/cover.png" alt="Refx Nexus 5 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install Wizard for Windows</h2>

<p align="center">
  <a href="https://lukman-pillai.github.io/refx-nexus-5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A network engineer at a small managed services provider, six months into using Refx Nexus 5. They run failover and traffic shaping for a dozen client sites, mostly retail and small offices, and spend most of the day watching links and editing policies.
​
## Opening question

> Q: What does a normal morning with Refx Nexus 5 actually look like?

Most mornings I pull up the Route Map and check which links took overnight hits. Yesterday one client's backup WAN flapped twice, and the rule set handled it without a page. From there I glance at the Policy Inspector, tweak a weight or two, and move on. The tool mostly stays out of my way.

## On the workflow

> Q: How do you start a new site in it?

I duplicate the nearest similar client profile, then strip it down. The Site Importer pulls the link inventory from a CSV in one go, so I don't hand type gateways anymore. After that the only real work is naming policies and setting the probe targets, which is maybe ten minutes per site.

> Q: What do you lean on mid-session?

The Live Flows panel, constantly. When someone says the internet is down, I sort by source and see within seconds whether it's a shaping rule, a dead probe, or an app they shouldn't be reaching. The Probe Editor is the other one, since a bad health check will trigger a failover nobody wanted.

> Q: How do you wrap up and hand off a job?

I export the site config from Policy Export as a versioned file, take a screenshot of the Route Map for the ticket, and let the audit log do the rest. Clients get a one page summary, not a config dump. The handover to another engineer is easy because the policy names are human readable.

## Hot takes
​
| Topic | Hot take |
| --- | --- |
| Failover thresholds | overrated at defaults, tune them per site |
| Shaping rules | best kept few and simple |
| Probe intervals | shorter is not always better |
| Policy names | worth learning early |
| Audit log | ignored until the first outage |

## Closing question

> Q: What would you tell someone starting with Refx Nexus 5 today?

Set the interface failover threshold on day one instead of trusting the defaults. Most of the surprise failovers I've seen were thresholds left untouched on a link that wasn't really dead. Do that and read the audit log for a week, and you'll understand the tool faster than any document.

## Notes

Refx Nexus 5 is a product of its respective vendor. Microsoft and Windows are trademarks of Microsoft Corporation. Routing and failover behavior depends on each site's configuration and should be validated before production use.

<!-- m:2f44e9675f -->

