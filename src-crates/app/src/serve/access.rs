//! Per-request rights for an explicitly shared host.

use std::collections::{BTreeMap, BTreeSet};

use akuna_core::indexing::{Index, SourceAccess};
use anyhow::{Result, ensure};
use oauth2::basic::BasicTokenType;
use oauth2::{
    ExtraTokenFields, StandardTokenIntrospectionResponse,
    TokenIntrospectionResponse,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::serve::browser::Browser;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Policy {
    pub(super) issuer: String,
    pub(super) resource: String,
    pub(super) introspection_endpoint: String,
    pub(super) client_id: String,
    pub(super) introspection_ca: Option<std::path::PathBuf>,
    pub(super) browser: Option<Browser>,
    tenants: BTreeSet<String>,
    pub(super) spaces: BTreeMap<String, Grants>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Grants {
    read: Option<Readers>,
    write: Option<Selection>,
    refresh: Option<Selection>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Readers {
    Broad(Audience),
    Selected(Selection),
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Audience {
    Public,
    Authenticated,
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Selection {
    users: BTreeMap<String, BTreeSet<String>>,
    groups: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub(super) struct BrokerClaims(Value);
impl ExtraTokenFields for BrokerClaims {}

pub(super) type Token =
    StandardTokenIntrospectionResponse<BrokerClaims, BasicTokenType>;

pub(super) struct Member<'a> {
    subject: &'a str,
    tenant: &'a str,
    groups: BTreeSet<&'a str>,
    scopes: BTreeSet<&'a str>,
}

impl Selection {
    fn matches(&self, member: &Member<'_>) -> bool {
        self.users
            .get(member.tenant)
            .is_some_and(|users| users.contains(member.subject))
            || self.groups.get(member.tenant).is_some_and(|allowed| {
                member.groups.iter().any(|group| allowed.contains(*group))
            })
    }
}

#[derive(Default, Clone)]
pub(super) struct Rights {
    pub(super) signed_in: Option<bool>,
    pub(super) reader_context: String,
    pub(super) indexed: BTreeSet<String>,
    pub(super) live: BTreeSet<String>,
    pub(super) write: BTreeSet<String>,
    pub(super) refresh: BTreeSet<String>,
}

impl Policy {
    pub(super) fn validate(&self, index: &Index) -> Result<()> {
        ensure!(
            !self.tenants.is_empty()
                && self.tenants.iter().all(|s| !s.trim().is_empty()),
            "specify trusted tenants"
        );
        for (name, grants) in &self.spaces {
            let space =
                index.spaces.iter().find(|s| s.name == *name).ok_or_else(
                    || anyhow::anyhow!("unknown shared Space {name}"),
                )?;
            ensure!(!space.follow, "shared Spaces cannot follow links");
            // Roots are already resolved by Index::resolve_paths, even offline.
            for other in &index.spaces {
                ensure!(
                    other.name == *name
                        || (!other.path.starts_with(&space.path)
                            && !space.path.starts_with(&other.path)),
                    "shared Spaces require disjoint directories"
                );
            }
            let read = match &grants.read {
                Some(Readers::Selected(selection)) => Some(selection),
                _ => None,
            };
            for selection in
                [read, grants.write.as_ref(), grants.refresh.as_ref()]
                    .into_iter()
                    .flatten()
            {
                ensure!(
                    selection
                        .groups
                        .keys()
                        .chain(selection.users.keys())
                        .all(|t| self.tenants.contains(t)),
                    "untrusted grant tenant for {name}"
                );
            }
        }
        Ok(())
    }

    // Trust only the broker's authenticated introspection response, never client claims.
    pub(super) fn member<'a>(
        &self,
        token: &'a Token,
        now: i64,
    ) -> Option<Member<'a>> {
        let claims = &token.extra_fields().0;
        let subject = token.sub()?;
        let tenant = claims["tenant"].as_str()?;
        if !token.active()
            || token.iss()? != self.issuer
            || token.aud()?.as_slice() != std::slice::from_ref(&self.resource)
            || claims["token_use"] != "access"
            || token.token_type()? != &BasicTokenType::Bearer
            || token.exp()?.timestamp() <= now
            || token.nbf().is_some_and(|n| n.timestamp() > now)
            || claims["principal"] != "delegated_user"
            || claims["membership"] != "member"
            || !self.tenants.contains(tenant)
            || subject.trim().is_empty()
            || token.client_id()?.as_str().trim().is_empty()
        {
            return None;
        }
        let scopes = token.scopes()?.iter().map(|s| s.as_str()).collect();
        let groups = if claims["groups_complete"] == true
            && claims.get("_claim_names").is_none()
            && claims.get("hasgroups").is_none()
            && claims.get("groups_overage").is_none()
        {
            claims["groups"]
                .as_array()
                .and_then(|values| {
                    values
                        .iter()
                        .map(|v| v.as_str().filter(|s| !s.trim().is_empty()))
                        .collect::<Option<_>>()
                })
                .unwrap_or_default()
        } else {
            BTreeSet::new()
        };
        Some(Member {
            subject,
            tenant,
            groups,
            scopes,
        })
    }

    pub(super) fn rights(
        &self,
        index: &Index,
        member: Option<&Member<'_>>,
        snapshot: bool,
    ) -> Rights {
        let mut rights = Rights {
            ..Default::default()
        };
        for space in &index.spaces {
            let name = &space.name;
            let Some(grants) = self.spaces.get(name) else {
                continue;
            };
            let reads = match &grants.read {
                Some(Readers::Broad(Audience::Public)) => true,
                Some(Readers::Broad(Audience::Authenticated)) => {
                    member.is_some()
                }
                Some(Readers::Selected(selection)) => {
                    member.is_some_and(|m| selection.matches(m))
                }
                None => false,
            };
            if reads && member.is_none_or(|m| m.scopes.contains("index:read")) {
                rights.indexed.insert(name.clone());
            }
            if snapshot {
                continue;
            }
            if reads
                && space.source_access != SourceAccess::Disabled
                && member.is_none_or(|m| m.scopes.contains("live:read"))
            {
                rights.live.insert(name.clone());
            }
            if let Some(m) = member {
                if space.source_access == SourceAccess::ReadWrite
                    && m.scopes.contains("live:write")
                    && grants.write.as_ref().is_some_and(|g| g.matches(m))
                {
                    rights.write.insert(name.clone());
                }
                if m.scopes.contains("index:refresh")
                    && grants.refresh.as_ref().is_some_and(|g| g.matches(m))
                {
                    rights.refresh.insert(name.clone());
                }
            }
        }
        rights
    }
}
