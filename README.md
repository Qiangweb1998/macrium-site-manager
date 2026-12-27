<h1 align="center">Macrium Site Manager - Centralized Endpoint Backup Console for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-ff8c00?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Macrium Site Manager - disk imaging, centralized backup, restore policies, web console</i></p>

<p align="center"><img src="./assets/cover.png" alt="Macrium Site Manager on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://qiangweb1998.github.io/macrium-site-manager/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user
​
A systems admin at a regional manufacturer, running Site Manager for six years. Manages roughly 240 Windows 10/11 endpoints across three sites, scheduling images and rehearsing restores in the web console.

## Opening question

> Q: What does a normal day with Site Manager actually look like?
​
Most mornings start in the console, scanning the Computer View for machines that missed a scheduled image overnight. Anything flagged gets checked against its policy in the Definition editor. If a machine is genuinely offline, a quick job gets queued for when it reconnects. The rest of the day is usually quiet, which is the point.

## On the workflow

> Q: How do you start a new site or a fresh set of machines in Site Manager?

One policy group per site, set up once in the Definition editor. I pin the schedule to a maintenance window, pick the disk set, and let the policy pick up new machines as they appear in the Computer View. It is a ten minute job per site and then you rarely touch the schedule again.

> Q: What does the middle of a working session look like when something is off?

Usually a machine failed a backup, or a restore is being rehearsed. I open the Repository Browser, find the last good image, and check its integrity. If a restore test is needed, I pull it to a spare machine through the scheduled restore task and watch it complete. The console keeps the evidence for the next audit.

> Q: And how do you wrap up and deliver results to whoever asks?

End of the month means a report. I export the backup status and restore history from the console into a summary for the audit file. If a site lead wants proof a machine can be restored, I hand over the restore task log from those rehearsals. Very little of the reporting is manual now.

## Hot takes

| Topic | Hot take |
|---|---|
| Retention | keep at defaults until you have a problem |
| Policy groups | worth learning early |
| Restore rehearsals | underrated, do them quarterly |
| Repository size | overthink it and you will overbuy |
| Web console | the only view I actually use |

## Closing question

> Q: What would you tell someone starting with Macrium Site Manager today?

Set up one policy group per site before you enrol a single machine, and turn on a scheduled restore test from the first week. That habit caught two bad images for us in year one. Everything else in the console follows from those two decisions.

## Notes
​
Macrium Site Manager is a product of Macrium Software. This page is an independent user account. For version specific behaviour, licence terms and support, consult Macrium Software's official documentation.

<!-- m:26227cc266 -->
