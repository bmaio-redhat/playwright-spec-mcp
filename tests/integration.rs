/// Integration tests against the real kubevirt-ui playwright project.
/// These are skipped automatically when the project isn't present.

use playwright_spec_mcp::tools::parser::{find_spec_files, parse_spec};
use playwright_spec_mcp::tools::std_docs::{find_all_std_docs, find_std_for_spec};

const TESTS_ROOT: &str =
    "/home/bmaio/Developer/Projects/kubevirt-ui/playwright/tests";
const DOCS_ROOT: &str =
    "/home/bmaio/Developer/Projects/kubevirt-ui/playwright/docs";

fn project_present() -> bool {
    std::path::Path::new(TESTS_ROOT).exists() && std::path::Path::new(DOCS_ROOT).exists()
}

#[test]
fn finds_spec_files_in_real_project() {
    if !project_present() { return; }
    let files = find_spec_files(TESTS_ROOT);
    assert!(!files.is_empty(), "should find spec files");
    assert!(files.iter().all(|f| f.ends_with(".spec.ts")));
    // Known files must exist
    assert!(files.contains(&"tier1/checkups/checkups.spec.ts".to_string()));
    assert!(files.contains(&"tier2/networking/hotplug.spec.ts".to_string()));
}

#[test]
fn parses_checkups_spec() {
    if !project_present() { return; }
    let src = std::fs::read_to_string(
        format!("{}/tier1/checkups/checkups.spec.ts", TESTS_ROOT)
    ).unwrap();
    let spec = parse_spec(&src, "tier1/checkups/checkups.spec.ts");

    // Top-level suite name resolved from const SUITE = 'Checkups page'
    assert_eq!(spec.suites.len(), 1);
    assert_eq!(spec.suites[0].name, "Checkups page");

    // Nested describe 'Network latency'
    let nested = &spec.suites[0].nested;
    assert_eq!(nested.len(), 1);
    assert_eq!(nested[0].name, "Network latency");
    assert_eq!(nested[0].tests.len(), 2);

    // @nonpriv tag on the second nested test
    let nonpriv_test = &nested[0].tests[1];
    assert!(nonpriv_test.tags.contains(&"@nonpriv".to_string()));
}

#[test]
fn parses_hotplug_spec_jira_ids() {
    if !project_present() { return; }
    let src = std::fs::read_to_string(
        format!("{}/tier2/networking/hotplug.spec.ts", TESTS_ROOT)
    ).unwrap();
    let spec = parse_spec(&src, "tier2/networking/hotplug.spec.ts");

    let all_tests: Vec<_> = spec.suites.iter()
        .flat_map(|s| s.tests.iter())
        .collect();

    let jira_ids: Vec<_> = all_tests.iter()
        .filter_map(|tc| tc.jira_id.as_deref())
        .collect();

    assert!(jira_ids.contains(&"CNV-10789"), "CNV-10789 should be parsed");
    assert!(jira_ids.contains(&"CNV-10790"), "CNV-10790 should be parsed");
}

#[test]
fn std_found_for_checkups_spec() {
    if !project_present() { return; }
    let results = find_std_for_spec(DOCS_ROOT, "tier1/checkups/checkups.spec.ts");
    assert!(!results.is_empty(), "should find STD for checkups");
    assert!(results[0].rel_path.contains("checkups"));
    assert!(results[0].content.contains("Software Test Description"));
}

#[test]
fn std_found_for_vm_actions_spec() {
    if !project_present() { return; }
    // vm-lifecycle-actions.spec.ts should resolve to vm-actions.md
    let results = find_std_for_spec(
        DOCS_ROOT,
        "tier1/virtualmachines/vm-actions/vm-lifecycle-actions.spec.ts",
    );
    assert!(!results.is_empty(), "should find STD for vm-actions");
    assert!(results[0].rel_path.contains("vm-actions"));
}

#[test]
fn all_std_docs_count_is_reasonable() {
    if !project_present() { return; }
    let docs = find_all_std_docs(DOCS_ROOT, None);
    assert!(docs.len() > 10, "should find many STD docs");
    // No READMEs or templates
    assert!(docs.iter().all(|d| !d.rel_path.ends_with("README.md")));
    assert!(docs.iter().all(|d| !d.rel_path.ends_with("STD-TEMPLATE.md")));
}

#[test]
fn tier1_std_filter() {
    if !project_present() { return; }
    let docs = find_all_std_docs(DOCS_ROOT, Some("tier1"));
    assert!(!docs.is_empty());
    assert!(docs.iter().all(|d| d.rel_path.contains("tier1")));
}
