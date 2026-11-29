//! `ForgejoNamespacePolicy` rules — shared by the admission webhook and the
//! reconcilers' own re-check. The engine is the kit's
//! (`weebo_kit_domain::allow_list`); this module binds it to Forgejo's
//! kinds and to the dimensions a request is scoped by: the
//! `ForgejoOrganization`s and `ForgejoUser`s it references, and the
//! template repositories it generates from by Forgejo name. See
//! `.prompt/plan.md`, "Sécurité opérationnelle & déploiement".

use std::collections::{BTreeMap, BTreeSet};

pub use weebo_kit_domain::allow_list::{Decision, Effect};

/// Named in denial messages.
pub const POLICY_KIND: &str = "ForgejoNamespacePolicy";
/// Scope dimension: `ForgejoOrganization` CR names. The only dimension
/// matched by pattern in the kit (exact name, `*`, prefix glob such as
/// `team-*`); `users` stays exact, or `allowedUsers: ["*"]` would name
/// every site admin and `@instance-admin`.
pub const ORGANIZATIONS: &str = "organizations";
/// Scope dimension: `ForgejoUser` CR names.
pub const USERS: &str = "users";
/// Scope dimension: template repositories, by Forgejo `owner/name`. Unlike
/// the CR-name dimensions, a rule lists patterns: exact names, `*`, or a
/// prefix glob such as `batlehub/*`.
pub const TEMPLATES: &str = "templates";

/// Namespaced kinds the allow-list governs (cluster-scoped kinds are
/// governed by cluster RBAC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    User,
    UserKey,
    Organization,
    Team,
    Repository,
    Webhook,
    DeployKey,
    OAuth2Application,
    AccessToken,
}

impl Kind {
    pub fn from_kind_name(kind: &str) -> Option<Self> {
        Some(match kind {
            "ForgejoUser" => Kind::User,
            "ForgejoUserKey" => Kind::UserKey,
            "ForgejoOrganization" => Kind::Organization,
            "ForgejoTeam" => Kind::Team,
            "ForgejoRepository" => Kind::Repository,
            "ForgejoWebhook" => Kind::Webhook,
            "ForgejoDeployKey" => Kind::DeployKey,
            "ForgejoOAuth2Application" => Kind::OAuth2Application,
            "ForgejoAccessToken" => Kind::AccessToken,
            _ => return None,
        })
    }
}

/// Stands for the operator's own admin account among a request's users —
/// what an OAuth2 application without `ownerRef` is created under. Never a
/// valid `ForgejoUser` name, so a rule restricting `allowedUsers` covers it
/// only when it lists this value explicitly.
pub const INSTANCE_ADMIN: &str = "@instance-admin";

pub type Rule = weebo_kit_domain::allow_list::Rule<Kind>;
pub type Request<'a> = weebo_kit_domain::allow_list::Request<'a, Kind>;

/// A rule from its `ForgejoNamespacePolicy` fields (`None` = any).
pub fn rule(
    namespaces: Vec<String>,
    kinds: Vec<Kind>,
    organizations: Option<Vec<String>>,
    users: Option<Vec<String>>,
    templates: Option<Vec<String>>,
    effect: Effect,
) -> Rule {
    let scopes = [
        (ORGANIZATIONS, organizations),
        (USERS, users),
        (TEMPLATES, templates),
    ]
    .into_iter()
    .filter_map(|(dimension, names)| Some((dimension.to_string(), names?)))
    .collect();
    Rule {
        namespaces,
        kinds,
        scopes,
        patterned: BTreeSet::from([ORGANIZATIONS]),
        effect,
    }
}

/// What a namespaced CR in `namespace` asks for.
pub fn request<'a>(
    namespace: &'a str,
    kind: Kind,
    organizations: &'a [String],
    users: &'a [String],
    templates: &'a [String],
) -> Request<'a> {
    Request {
        namespace,
        kind,
        references: BTreeMap::from([
            (ORGANIZATIONS, organizations),
            (USERS, users),
            (TEMPLATES, templates),
        ]),
    }
}

/// See `weebo_kit_domain::allow_list::evaluate`: allow everything while no
/// `ForgejoNamespacePolicy` exists, default-deny as soon as one does; deny
/// always wins.
pub fn evaluate(request: &Request<'_>, rules: &[Rule], policies_exist: bool) -> Decision {
    // The kit matches scopes by exact name: replace each rule's template
    // patterns by the requested templates they match, which decides the
    // same as matching the patterns themselves.
    let asked = request.references.get(TEMPLATES).copied().unwrap_or(&[]);
    // Forgejo compares organization and user names without case: so does
    // the policy, or `a-B` would slip past a Deny written for `a-b`.
    let lower = |names: &[String]| -> Vec<String> {
        names.iter().map(|n| n.to_ascii_lowercase()).collect()
    };
    let organizations = lower(
        request
            .references
            .get(ORGANIZATIONS)
            .copied()
            .unwrap_or(&[]),
    );
    let users = lower(request.references.get(USERS).copied().unwrap_or(&[]));
    let mut request = request.clone();
    request.references.insert(ORGANIZATIONS, &organizations);
    request.references.insert(USERS, &users);
    let request = &request;
    let rules: Vec<Rule> = rules
        .iter()
        .map(|rule| {
            let mut rule = rule.clone();
            for dimension in [ORGANIZATIONS, USERS] {
                if let Some(names) = rule.scopes.get_mut(dimension) {
                    *names = lower(names);
                }
            }
            if let Some(patterns) = rule.scopes.get_mut(TEMPLATES) {
                *patterns = asked
                    .iter()
                    .filter(|t| patterns.iter().any(|p| glob_matches(p, t)))
                    .cloned()
                    .collect();
            }
            rule
        })
        .collect();
    weebo_kit_domain::allow_list::evaluate(POLICY_KIND, request, &rules, policies_exist)
}

/// Exact name, `*`, or a prefix glob (`batlehub/*`) — the same syntax as
/// namespace patterns.
fn glob_matches(pattern: &str, name: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => name.starts_with(prefix),
        None => pattern == name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn organizations_and_users_scope_the_rules() {
        let rules = [rule(
            s(&["team-*"]),
            vec![Kind::Repository, Kind::AccessToken],
            Some(s(&["weebo"])),
            Some(s(&["ci-bot"])),
            None,
            Effect::Allow,
        )];
        let weebo = s(&["weebo"]);
        let admin = s(&["admin-bot"]);
        assert_eq!(
            evaluate(
                &request("team-a", Kind::Repository, &weebo, &[], &[]),
                &rules,
                true
            ),
            Decision::Allowed
        );
        let denied = evaluate(
            &request("team-a", Kind::AccessToken, &[], &admin, &[]),
            &rules,
            true,
        );
        assert_eq!(
            denied,
            Decision::Denied(
                "no ForgejoNamespacePolicy rule allows AccessToken in namespace \"team-a\" \
                 with users [\"admin-bot\"]"
                    .into()
            )
        );
    }

    #[test]
    fn organizations_match_patterns_users_do_not() {
        let rules = [
            rule(
                s(&["team-portail"]),
                vec![Kind::Organization],
                Some(s(&["portail-*"])),
                Some(s(&["*"])),
                None,
                Effect::Allow,
            ),
            rule(
                s(&["team-portail"]),
                vec![Kind::Organization],
                Some(s(&["portail-ops", "portail-ops-*"])),
                None,
                None,
                Effect::Deny,
            ),
        ];
        let ask = |org: &str, user: &str| {
            evaluate(
                &request(
                    "team-portail",
                    Kind::Organization,
                    &s(&[org]),
                    &s(&[user]),
                    &[],
                ),
                &rules,
                true,
            )
        };
        assert_eq!(ask("portail-sdk", "*"), Decision::Allowed);
        // `allowedUsers: ["*"]` is the literal name, never "anyone".
        assert!(matches!(ask("portail-sdk", "max"), Decision::Denied(_)));
        assert!(matches!(
            ask("portail-sdk", INSTANCE_ADMIN),
            Decision::Denied(_)
        ));
        assert!(matches!(ask("portail", "*"), Decision::Denied(_)));
        assert!(matches!(ask("weebo-x", "*"), Decision::Denied(_)));
        // Case never changes a decision, either way.
        assert_eq!(ask("Portail-SDK", "*"), Decision::Allowed);
        assert!(matches!(ask("portail-OPS", "*"), Decision::Denied(_)));
        assert!(matches!(ask("Portail-Ops-ci", "*"), Decision::Denied(_)));
        // Another team's prefix, carved out by a generated Deny.
        assert!(matches!(ask("portail-ops", "*"), Decision::Denied(_)));
        assert!(matches!(ask("portail-ops-ci", "*"), Decision::Denied(_)));
    }

    #[test]
    fn unset_scopes_cover_anything() {
        let rules = [rule(
            s(&["*"]),
            vec![Kind::Webhook],
            None,
            None,
            None,
            Effect::Allow,
        )];
        let weebo = s(&["weebo"]);
        assert_eq!(
            evaluate(&request("x", Kind::Webhook, &weebo, &[], &[]), &rules, true),
            Decision::Allowed
        );
    }

    #[test]
    fn templates_match_exact_names_and_prefix_globs() {
        let allow = [rule(
            s(&["team-*"]),
            vec![Kind::Repository],
            None,
            None,
            Some(s(&["batlehub/*", "infra/base"])),
            Effect::Allow,
        )];
        let ask = |templates: &[String]| -> Decision {
            evaluate(
                &request("team-a", Kind::Repository, &[], &[], templates),
                &allow,
                true,
            )
        };
        assert_eq!(ask(&s(&["batlehub/weebo-base"])), Decision::Allowed);
        assert_eq!(ask(&s(&["infra/base"])), Decision::Allowed);
        assert_eq!(ask(&[]), Decision::Allowed, "no template, nothing to cover");
        assert_eq!(
            ask(&s(&["infra/base-2"])),
            Decision::Denied(
                "no ForgejoNamespacePolicy rule allows Repository in namespace \"team-a\" \
                 with templates [\"infra/base-2\"]"
                    .into()
            )
        );
        assert!(matches!(ask(&s(&["batlehub2/x"])), Decision::Denied(_)));

        let mut rules = allow.to_vec();
        rules.push(rule(
            s(&["*"]),
            vec![Kind::Repository],
            None,
            None,
            Some(s(&["batlehub/secret-*"])),
            Effect::Deny,
        ));
        let ask = |templates: &[String]| -> Decision {
            evaluate(
                &request("team-a", Kind::Repository, &[], &[], templates),
                &rules,
                true,
            )
        };
        assert!(matches!(
            ask(&s(&["batlehub/secret-sauce"])),
            Decision::Denied(_)
        ));
        assert_eq!(ask(&s(&["batlehub/weebo-base"])), Decision::Allowed);
        assert_eq!(ask(&[]), Decision::Allowed, "a scoped Deny needs a hit");
    }

    #[test]
    fn kind_names_round_trip() {
        for k in [
            "ForgejoUser",
            "ForgejoUserKey",
            "ForgejoOrganization",
            "ForgejoTeam",
            "ForgejoRepository",
            "ForgejoWebhook",
            "ForgejoDeployKey",
            "ForgejoOAuth2Application",
            "ForgejoAccessToken",
        ] {
            assert!(Kind::from_kind_name(k).is_some(), "{k}");
        }
        assert_eq!(Kind::from_kind_name("ForgejoInstance"), None);
    }
}
