# Files of earlier versions, and saves that fail

What happens to a file another version wrote, and to a file when saving it goes
wrong, with the test that holds each (#1497).

## What is read

| File | From | What happens | Held by |
|---|---|---|---|
| **A case** (`.sacm`, `.sacm.xmi`) | 0.4.0 and later | Opens with its meaning kept, and is saved with it kept | `kept.rs` over every release since 0.5.0; the samples (`save.rs`) |
| | The C++ application, up to 0.3.0-alpha.3 | Refused as it opens (SACM-XMI-008, naming its namespace), and not changed. The `cpp` branch's `sacm_cli export` writes it as SACM 2.3 | `a_file_of_the_cpp_application_is_refused_by_its_namespace` |
| | Another tool, SACM 2.3 | Opens. The first save writes it in our layout, its meaning the same | the samples |
| | Another tool, an earlier SACM | Refused, as the C++ application's is | the same |
| | A GSN Metamodel file | Opens read-only, and can be imported as a new case | `gsn_metamodel.rs`, `gsn_metamodel_import.rs` |
| **What SACM does not have**, in a case | Another tool | Named as an error in Problems, and written back as it was | `what_sacm_does_not_have_is_written_back_as_it_was` |
| **A review report** (`.review.json`) | 0.4.0-alpha.1 and later (versions 4 to 13) | Read. The next save writes version 13 | `kept.rs`; `reports.rs` of af-review, a file for each version |
| | A later version | Refused with its version (AF-REPORT-002), and not changed | `reports.rs` of af-review |
| | One with a field we do not know | Refused, naming it (AF-REPORT-004), so that a save cannot drop it | the same |
| **A recovery copy** | This version or an earlier | Offered and restored | `kept.rs`; `recovery.rs` |
| | A later version, or a damaged one | Set aside beside the file and said once; deleted only when the user discards it | `copies.rs` of af-desktop |

Nothing is converted in place. An older file changes only when it is saved, and
a refused one never does.

## The files kept from each release

`testdata/releases/<version>/` holds files that release's own code wrote: ten
cases that between them have each node, mark, register, module, contract and
pattern, a review report, and a recovery copy. From 0.11.0 there is a second
review (`answered`), with the confirmations and the proposals that answer
several findings which that release was the first to write (#1929). Beside each is what that release
said it means, a line for each node, line, finding and proposal. Every later
version must read them to the same lines, and save each case with every element,
attribute and text it holds. They are invented cases, and are never
written again.

A release's pull request makes its own, once:

```bash
cargo run -p af-api --example kept
```

`every_release_since_0_5_0_has_its_files_kept` fails when it did not.

When a format changes so that an older file is no longer read, the test over
that release fails. The change then says what a user does, here and under
**Upgrading** in the changelog, and the test expects the refusal.

## When a save goes wrong

| | The file | The user | Held by |
|---|---|---|---|
| The disk fills half way | As it was; nothing is left beside it | Told (AF-SAVE-005); still not saved | `a_disk_full_half_way_leaves_the_file_as_it_was_and_nothing_beside_it` (af-files) |
| The application or the computer stops half way | As it was | Offered the recovery copy at the next open | `a_process_ended_half_way_leaves_the_file_as_it_was_and_the_next_save_is_made` (af-files); `a_crash_leaves_the_copy_kept_before_it_to_be_offered_again` (af-desktop) |
| The file is read-only, in use, or the folder may not be written | As it was | Told (AF-SAVE-005); still not saved | `a_read_only_file_is_not_written`, `a_save_the_system_refuses_leaves_the_file_as_it_was` (af-desktop) |
| The file changed on disk since it was opened | The other's change stands | Told (AF-SAVE-004), and offered Save As | `a_file_changed_on_disk_since_it_was_opened_is_not_overwritten` (af-desktop) |
| The file was gone, and another program makes one there as it is saved | The other's file stands | Told (AF-SAVE-004), and offered Save As | `a_file_made_since_it_was_found_gone_is_not_written_over` (af-desktop); `a_new_file_is_made_whole_and_never_over_one_that_is_there` (af-files) |
| The review's report changed on disk since it was opened or saved | The other's change stands; the case is saved | Told (AF-REPORT-016), and offered Save Review As; the review still not saved, and in the recovery copy | `issue_1746_a_report_changed_on_disk_is_not_overwritten_by_a_save` (af-desktop) |
| Windows refuses to replace the case, the report or the recovery copy for a moment (a virus scanner) | Written once it is let go of; what another program wrote meanwhile stands | Nothing said, or, refused for longer, told (AF-SAVE-005, AF-RECOVER-004); changed meanwhile, told (AF-SAVE-004, AF-REPORT-016) | `refused_for_a_moment.rs` (af-desktop); `a_replacement_refused_for_a_moment_is_tried_again_after_a_look` (af-files) |
| The case's file or the report cannot be read before a save, so it may have changed | As it was | Told (AF-SAVE-015, AF-REPORT-017), and offered Save As or Save Review As; still not saved | `issue_1746_a_file_that_cannot_be_read_is_not_overwritten_unasked`, `issue_1746_a_file_held_open_is_read_again_and_then_not_overwritten` (af-desktop) |
| What would be written does not read back the same | As it was | Told (AF-SAVE-003) | S1 of [saving](../roadmap/milestone-2-save.md) |
| The case is saved, and then its review cannot be | The case is new, the report as it was | Told; the review still not saved, and in the recovery copy | `a_report_refused_after_the_case_leaves_the_case_saved_and_the_review_not` (af-desktop) |
| The recovery copy cannot be written | | Told (AF-RECOVER-004), by the keep a second after the change or the save; the copy from before a save is kept while the new one cannot be written | `useDocument.test.tsx` for what is told; `a_save_whose_new_copy_cannot_be_written_leaves_the_one_that_holds_the_review` (af-desktop) and `webRecovery.test.ts` for what is kept |
| Two windows change one case, and both stop half way | As it was | Offered the copy of each at the next open | `issue_1828_two_windows_on_one_case_keep_a_copy_each` (af-desktop); `webRecovery.test.ts` |
| A window is at work on a case that another opens | As it was | The other is told that there are changes (AF-RECOVER-011), is not asked about its copy, and cannot restore, discard or write over it | `issue_1828_the_copy_of_a_window_still_open_is_neither_offered_nor_removed`, `issue_1828_a_window_of_another_process_keeps_its_copy_until_it_ends` (af-desktop); `webRecovery.test.ts`; `ui/e2e/recovery.spec.ts` |
| Nothing tells whether a window is at work (a drive without locks, a folder that is read only) | As it was | Offered the copy; restored, it stays, and is offered again until it is discarded | `issue_1828_where_there_are_no_locks_a_copy_restored_is_left` (af-desktop); `webRecovery.test.ts` |
| The recovery copy cannot be deleted | | Told, once; tried again at each keep, and not offered again in this run | `issue_1795_a_copy_that_cannot_be_deleted_is_said_and_tried_again`, `issue_1795_a_discard_that_fails_says_so` (af-desktop) |
| The browser's storage fails as the recovery copy, or those set aside, are read | | Read again, else told (AF-RECOVER-010); it is kept, and offered later | `webRecovery.test.ts`; `ui/e2e/recovery.spec.ts` |

**In a browser** a save is a download, and the page is not told whether it
reached the disk. The case counts as saved once it is handed over; the review
that went with it is kept in the browser, and offered when the case is opened
again, until it is saved or opened (`ui/e2e/reports.spec.ts`).

**Not covered.** Whether a flushed file survives a power cut is the disk's and
the file system's to keep; no test here cuts the power. A process stopped half
way leaves its temporary file, `.<name>.af-save-<number>`, beside the case, the number new for each save: it
is safe to delete, and is not deleted for you, as another window may be writing
it.
