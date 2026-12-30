//! The name a `megastructures` row is written with.

use crate::format::save::planet_entity;
use crate::message::Message;
use crate::ops::rules::{Form, check_text};
use crate::ops::{BuiltName, NamedAfter, OpError};
use crate::projections::name::{NameTemplate, format};
use crate::projections::read;
use crate::session::Session;

/// `built` as it reads for a row of `system` on `body`; refused after the body of a row on none.
pub(crate) fn built_name(
    s: &Session,
    system: u32,
    body: Option<u32>,
    built: &BuiltName,
    refuse: impl Fn(Message) -> OpError,
) -> Result<NameTemplate, OpError> {
    let after = match (built.after, body) {
        (NamedAfter::System, _) => {
            let node = s.graph.systems.get(&system);
            node.ok_or(OpError::UnknownSystem(system))?.name.clone()
        }
        (NamedAfter::Body, Some(body)) => {
            let (node, src) = planet_entity(&s.doc, body)?;
            read::name(&node, src)
        }
        (NamedAfter::Body, None) => {
            return Err(refuse(Message::new("errors.reason.named_after_nothing")));
        }
    };
    Ok(format(&built.key, vec![(&built.variable, after)]))
}

/// Refuse a row name with a key or variable that cannot be written.
pub(crate) fn check_name(name: &NameTemplate) -> Result<(), OpError> {
    check_text("errors.what.name_key", &name.key, Form::Quoted)?;
    for variable in &name.variables {
        check_text("errors.what.name_variable", &variable.name, Form::Quoted)?;
        check_name(&variable.value)?;
    }
    Ok(())
}

/// Refuse a name to build with a key or variable that cannot be written.
pub(crate) fn check_built(built: &BuiltName) -> Result<(), OpError> {
    check_text("errors.what.name_key", &built.key, Form::Quoted)?;
    check_text("errors.what.name_variable", &built.variable, Form::Quoted)
}
