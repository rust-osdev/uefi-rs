// SPDX-License-Identifier: MIT OR Apache-2.0

use super::node::{Node, is_node_attr};
use heck::ToUpperCamelCase;
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Ident, ImplItem, Item, ItemMod, ItemStruct};

#[derive(Clone)]
pub struct DeviceType(Ident);

impl DeviceType {
    pub const fn module_ident(&self) -> &Ident {
        &self.0
    }

    pub fn const_ident(&self) -> Ident {
        Ident::new(&self.upper_name(), Span::call_site())
    }

    pub fn upper_name(&self) -> String {
        self.0.to_string().to_uppercase()
    }

    pub fn camel_name(&self) -> String {
        self.0.to_string().to_upper_camel_case()
    }
}

pub struct NodeGroup {
    device_type: DeviceType,

    /// Device path node specifications.
    nodes: Vec<Node>,

    /// Non-node items in the group that are passed through unchanged to
    /// the packed module.
    friends: Vec<Item>,

    /// Non-node items in the group that are passed through unchanged to
    /// the build module.
    build_friends: Vec<Item>,

    /// Non-node items in the group that are passed through unchanged to
    /// the uefi-raw module only.
    raw_friends: Vec<Item>,
}

impl NodeGroup {
    pub fn parse(module: &ItemMod) -> Self {
        let items = &module.content.as_ref().unwrap().1;

        let device_type = DeviceType(module.ident.clone());

        let mut group = Self {
            device_type,
            nodes: Vec::new(),
            friends: Vec::new(),
            build_friends: Vec::new(),
            raw_friends: Vec::new(),
        };

        for item in items {
            if let Some(struct_item) = get_node_struct(item) {
                group
                    .nodes
                    .push(Node::parse(struct_item, &group.device_type));
            } else {
                let mut item = item.clone();
                if has_attr(&item, "build") {
                    remove_attr(&mut item, "build");
                    group.build_friends.push(item);
                } else if has_attr(&item, "raw") {
                    remove_attr(&mut item, "raw");
                    group.raw_friends.push(item);
                } else {
                    group.friends.push(item);
                }
            }
        }

        group
    }

    pub fn gen_raw_module(&self) -> TokenStream {
        let module_ident = &self.device_type.module_ident();
        let nodes = self.nodes.iter().map(Node::gen_raw_struct);
        let friends = &self.friends;
        let raw_friends = &self.raw_friends;
        let doc = format!(
            " Device path nodes for [`DeviceType::{}`].",
            self.device_type.const_ident()
        );

        // Only pass through the non-node items that fit uefi-raw: structs and
        // macro invocations (i.e. `bitflags`) that define field types, and
        // impl blocks that only contain constants (e.g. the GUIDs of
        // `messaging::Vendor`). The other items are written for the node types
        // of the uefi crate: accessor methods and helper functions that work
        // on unsized node data, and Rust enums, which uefi-raw does not allow.
        // Leaving them out keeps the uefi-raw nodes plain data definitions.
        let friends = friends.iter().filter(|f| match f {
            Item::Struct(_) | Item::Macro(_) => true,
            Item::Impl(item) => item
                .items
                .iter()
                .all(|item| matches!(item, ImplItem::Const(_))),
            _ => false,
        });

        quote!(
            #[doc = #doc]
            pub mod #module_ident {
                use super::*;

                #(#nodes)*
                #(#friends)*
                #(#raw_friends)*
            }
        )
    }

    pub fn gen_packed_module(&self) -> TokenStream {
        let module_ident = &self.device_type.module_ident();
        let nodes = self.nodes.iter().map(Node::gen_packed_code);
        let friends = &self.friends;
        let doc = format!(
            " Device path nodes for [`DeviceType::{}`].",
            self.device_type.const_ident()
        );

        quote!(
            #[doc = #doc]
            pub mod #module_ident {
                use super::*;

                #(#nodes)*
                #(#friends)*
            }
        )
    }

    pub fn gen_builder_module(&self) -> TokenStream {
        let module_ident = &self.device_type.module_ident();
        let nodes = self.nodes.iter().map(Node::gen_builder_code);
        let friends = &self.build_friends;
        let doc = format!(
            " Device path build nodes for [`DeviceType::{}`].",
            self.device_type.const_ident()
        );

        quote!(
            #[doc = #doc]
            pub mod #module_ident {
                use super::*;

                #(#nodes)*
                #(#friends)*
            }
        )
    }

    /// Generate the `DevicePathNodeEnum` enum.
    pub fn gen_node_enum(groups: &[Self]) -> TokenStream {
        let variant_name = |module: &Self, node: &Node| {
            Ident::new(
                &format!("{}{}", module.device_type.camel_name(), node.struct_ident),
                Span::call_site(),
            )
        };

        let variants = groups.iter().flat_map(|module| {
            module.nodes.iter().map(|node| {
                let module_name = &module.device_type.module_ident();
                let struct_ident = &node.struct_ident;
                let variant_name = variant_name(module, node);
                let docs = &node.docs;
                quote!(
                    #(#docs)*
                    #variant_name(&'a #module_name::#struct_ident)
                )
            })
        });

        let try_from_arms = groups.iter().flat_map(|module| {
            module.nodes.iter().map(|node| {
                let variant_name = variant_name(module, node);

                let device_type = &node.device_type.const_ident();
                let sub_type = &node.sub_type;

                quote!(
                    (DeviceType::#device_type, DeviceSubType::#sub_type) =>
                        Self::#variant_name(node.try_into()?)
                )
            })
        });

        quote!(
            /// Enum of references to all the different device path node
            /// types. Return type of [`DevicePathNode::as_enum`].
            #[derive(Debug)]
            pub enum DevicePathNodeEnum<'a> {
                #(#variants),*
            }

            impl TryFrom<&DevicePathNode> for DevicePathNodeEnum<'_> {
                type Error = NodeConversionError;

                fn try_from(node: &DevicePathNode) -> Result<Self, Self::Error> {
                    Ok(match node.full_type() {
                        #(#try_from_arms),*,
                        _ => return Err(NodeConversionError::UnsupportedType),
                    })
                }
            }
        )
    }
}

fn has_attr(item: &Item, name: &str) -> bool {
    let attrs = match item {
        Item::Const(item) => &item.attrs,
        Item::Impl(item) => &item.attrs,
        Item::Macro(item) => &item.attrs,
        Item::Struct(item) => &item.attrs,
        _ => return false,
    };

    attrs.iter().any(|attr| attr.path().is_ident(name))
}

fn remove_attr(item: &mut Item, name: &str) {
    let attrs = match item {
        Item::Const(item) => &mut item.attrs,
        Item::Impl(item) => &mut item.attrs,
        Item::Macro(item) => &mut item.attrs,
        Item::Struct(item) => &mut item.attrs,
        _ => return,
    };

    attrs.retain(|attr| !attr.path().is_ident(name));
}

/// Check if the item is a struct with the `#[node(...)]`
/// attribute. Return the item as an `&ItemStruct` if so, otherwise
/// return None.
fn get_node_struct(item: &Item) -> Option<&ItemStruct> {
    if let Item::Struct(item) = item
        && item.attrs.iter().any(is_node_attr)
    {
        return Some(item);
    }
    None
}
