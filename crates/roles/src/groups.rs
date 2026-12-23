//! The groups of a person, read from the value of the groups claim (ROL-1.1, SGN-6.3).

use ceyx_contracts::document::Node;

/// The groups of a person, as the identity provider sent them: each text exactly as written,
/// nothing trimmed or changed in case (SGN-6.1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Groups(Vec<String>);

impl Groups {
    /// The groups of the value of the configured groups claim. When the claim is missing
    /// (`None`) or is not a list of texts, the person has no groups (SGN-6.3): nothing is
    /// guessed from another claim, nor from the texts of a list that holds anything else.
    ///
    /// ```
    /// use ceyx_contracts::document::Node;
    /// use ceyx_roles::Groups;
    ///
    /// let claim = Node::List(vec![Node::Text("sales".to_owned()), Node::Text("staff".to_owned())]);
    /// let groups = Groups::from_claim(Some(&claim));
    /// assert!(groups.iter().eq(["sales", "staff"]));
    /// // A claim that is not a list of texts gives no groups.
    /// assert!(Groups::from_claim(Some(&Node::Text("sales".to_owned()))).is_empty());
    /// ```
    #[must_use]
    pub fn from_claim(claim: Option<&Node>) -> Self {
        let Some(Node::List(items)) = claim else {
            return Self::default();
        };
        items
            .iter()
            .map(|item| match item {
                Node::Text(group) => Some(group.clone()),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()
            .map_or_else(Self::default, Self)
    }

    /// Whether the person has no group.
    ///
    /// ```
    /// use ceyx_contracts::document::Node;
    /// use ceyx_roles::Groups;
    ///
    /// let claim = Node::List(vec![Node::Text("sales".to_owned()), Node::Text("staff".to_owned())]);
    /// assert!(!Groups::from_claim(Some(&claim)).is_empty());
    /// assert!(Groups::from_claim(None).is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The groups, in the order of the claim.
    ///
    /// ```
    /// use ceyx_contracts::document::Node;
    /// use ceyx_roles::Groups;
    ///
    /// let claim = Node::List(vec![Node::Text("sales".to_owned()), Node::Text("staff".to_owned())]);
    /// assert_eq!(Groups::from_claim(Some(&claim)).iter().next(), Some("sales"));
    /// ```
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(String::as_str)
    }
}
