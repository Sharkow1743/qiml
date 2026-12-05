use crate::error::{Error, Result};
use crate::model::{Document, Node, NodeBody, Param, ParamValue};
use serde::ser::{self, Serialize, Serializer};

/// Serialize any serde type `T` into an NBF string.
pub fn to_string<T: Serialize>(value: &T) -> Result<String> {
    let doc = to_document(value)?;
    doc.to_string()
}

/// Convert any serde type `T` into a `Document` AST.
pub fn to_document<T: Serialize>(value: &T) -> Result<Document> {
    let mut serializer = DocSerializer::new();
    value.serialize(&mut serializer)?;
    Ok(serializer.doc)
}

struct DocSerializer {
    doc: Document,
}

impl DocSerializer {
    fn new() -> Self {
        Self {
            doc: Document::new(),
        }
    }
}

impl<'a> Serializer for &'a mut DocSerializer {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = ser::Impossible<(), Error>;
    type SerializeTuple = ser::Impossible<(), Error>;
    type SerializeTupleStruct = ser::Impossible<(), Error>;
    type SerializeTupleVariant = ser::Impossible<(), Error>;
    type SerializeMap = DocMapSerializer<'a>;
    type SerializeStruct = DocMapSerializer<'a>;
    type SerializeStructVariant = ser::Impossible<(), Error>;

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap> {
        Ok(DocMapSerializer {
            doc: &mut self.doc,
            current_key: None,
        })
    }

    fn serialize_struct(self, _name: &'static str, len: usize) -> Result<Self::SerializeStruct> {
        self.serialize_map(Some(len))
    }

    fn serialize_bool(self, _v: bool) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_i8(self, _v: i8) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_i16(self, _v: i16) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_i32(self, _v: i32) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_i64(self, _v: i64) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_u8(self, _v: u8) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_u16(self, _v: u16) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_u32(self, _v: u32) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_u64(self, _v: u64) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_f32(self, _v: f32) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_f64(self, _v: f64) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_char(self, _v: char) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_str(self, _v: &str) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_bytes(self, _v: &[u8]) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_none(self) -> Result<()> {
        Ok(())
    }
    fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> Result<()> {
        value.serialize(self)
    }
    fn serialize_unit(self) -> Result<()> {
        Ok(())
    }
    fn serialize_unit_struct(self, _name: &'static str) -> Result<()> {
        Ok(())
    }
    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _idx: u32,
        _variant: &'static str,
    ) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<()> {
        value.serialize(self)
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _name: &'static str,
        _idx: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<()> {
        Err(Error::custom("root value must be a struct or map"))
    }
    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq> {
        Err(Error::custom("root value cannot be a sequence"))
    }
    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple> {
        Err(Error::custom("root value cannot be a tuple"))
    }
    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct> {
        Err(Error::custom("root value cannot be a tuple struct"))
    }
    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _idx: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant> {
        Err(Error::custom("root value cannot be a tuple variant"))
    }
    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _idx: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> {
        Err(Error::custom("root value cannot be a struct variant"))
    }
}

struct DocMapSerializer<'a> {
    doc: &'a mut Document,
    current_key: Option<String>,
}

impl<'a> ser::SerializeMap for DocMapSerializer<'a> {
    type Ok = ();
    type Error = Error;

    fn serialize_key<T: ?Sized + Serialize>(&mut self, key: &T) -> Result<()> {
        let key_str = to_value_string(key)?;
        self.current_key = Some(key_str);
        Ok(())
    }

    fn serialize_value<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<()> {
        let key = self
            .current_key
            .take()
            .ok_or_else(|| Error::custom("missing key in map serialization"))?;

        if key == "!header" {
            self.doc.header = Some(to_value_string(value)?);
            return Ok(());
        }

        let node = value_to_node(&key, value)?;
        self.doc.nodes.push(node);
        Ok(())
    }

    fn end(self) -> Result<()> {
        Ok(())
    }
}

impl<'a> ser::SerializeStruct for DocMapSerializer<'a> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<()> {
        ser::SerializeMap::serialize_key(self, key)?;
        ser::SerializeMap::serialize_value(self, value)
    }

    fn end(self) -> Result<()> {
        ser::SerializeMap::end(self)
    }
}

fn to_value_string<T: ?Sized + Serialize>(value: &T) -> Result<String> {
    struct StrSerializer;
    impl Serializer for StrSerializer {
        type Ok = String;
        type Error = Error;
        type SerializeSeq = ser::Impossible<String, Error>;
        type SerializeTuple = ser::Impossible<String, Error>;
        type SerializeTupleStruct = ser::Impossible<String, Error>;
        type SerializeTupleVariant = ser::Impossible<String, Error>;
        type SerializeMap = ser::Impossible<String, Error>;
        type SerializeStruct = ser::Impossible<String, Error>;
        type SerializeStructVariant = ser::Impossible<String, Error>;

        fn serialize_bool(self, v: bool) -> Result<String> {
            Ok(v.to_string())
        }
        fn serialize_i8(self, v: i8) -> Result<String> {
            Ok(v.to_string())
        }
        fn serialize_i16(self, v: i16) -> Result<String> {
            Ok(v.to_string())
        }
        fn serialize_i32(self, v: i32) -> Result<String> {
            Ok(v.to_string())
        }
        fn serialize_i64(self, v: i64) -> Result<String> {
            Ok(v.to_string())
        }
        fn serialize_u8(self, v: u8) -> Result<String> {
            Ok(v.to_string())
        }
        fn serialize_u16(self, v: u16) -> Result<String> {
            Ok(v.to_string())
        }
        fn serialize_u32(self, v: u32) -> Result<String> {
            Ok(v.to_string())
        }
        fn serialize_u64(self, v: u64) -> Result<String> {
            Ok(v.to_string())
        }
        fn serialize_f32(self, v: f32) -> Result<String> {
            Ok(v.to_string())
        }
        fn serialize_f64(self, v: f64) -> Result<String> {
            Ok(v.to_string())
        }
        fn serialize_char(self, v: char) -> Result<String> {
            Ok(v.to_string())
        }
        fn serialize_str(self, v: &str) -> Result<String> {
            Ok(v.to_string())
        }
        fn serialize_bytes(self, _v: &[u8]) -> Result<String> {
            Err(Error::custom("unsupported bytes in scalar string"))
        }
        fn serialize_none(self) -> Result<String> {
            Ok(String::new())
        }
        fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> Result<String> {
            value.serialize(self)
        }
        fn serialize_unit(self) -> Result<String> {
            Ok(String::new())
        }
        fn serialize_unit_struct(self, _name: &'static str) -> Result<String> {
            Ok(String::new())
        }
        fn serialize_unit_variant(
            self,
            _name: &'static str,
            _idx: u32,
            variant: &'static str,
        ) -> Result<String> {
            Ok(variant.to_string())
        }
        fn serialize_newtype_struct<T: ?Sized + Serialize>(
            self,
            _name: &'static str,
            value: &T,
        ) -> Result<String> {
            value.serialize(self)
        }
        fn serialize_newtype_variant<T: ?Sized + Serialize>(
            self,
            _name: &'static str,
            _idx: u32,
            variant: &'static str,
            _value: &T,
        ) -> Result<String> {
            Ok(variant.to_string())
        }
        fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq> {
            Err(Error::custom("cannot serialize seq to scalar string"))
        }
        fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple> {
            Err(Error::custom("cannot serialize tuple to scalar string"))
        }
        fn serialize_tuple_struct(
            self,
            _name: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeTupleStruct> {
            Err(Error::custom(
                "cannot serialize tuple struct to scalar string",
            ))
        }
        fn serialize_tuple_variant(
            self,
            _name: &'static str,
            _idx: u32,
            _variant: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeTupleVariant> {
            Err(Error::custom(
                "cannot serialize tuple variant to scalar string",
            ))
        }
        fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap> {
            Err(Error::custom("cannot serialize map to scalar string"))
        }
        fn serialize_struct(
            self,
            _name: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeStruct> {
            Err(Error::custom("cannot serialize struct to scalar string"))
        }
        fn serialize_struct_variant(
            self,
            _name: &'static str,
            _idx: u32,
            _variant: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeStructVariant> {
            Err(Error::custom(
                "cannot serialize struct variant to scalar string",
            ))
        }
    }

    value.serialize(StrSerializer)
}

struct StructToNode {
    name: String,
    params: Vec<Param>,
    children: Vec<Node>,
    text: Option<String>,
    footer: Option<String>,
    current_field: Option<String>,
}

struct NodeSeqSerializer<'a> {
    parent: &'a mut StructToNode,
}

impl<'a> ser::SerializeSeq for NodeSeqSerializer<'a> {
    type Ok = ();
    type Error = Error;

    fn serialize_element<V: ?Sized + Serialize>(&mut self, element: &V) -> Result<()> {
        let child = value_to_node("item", element)?;
        self.parent.children.push(child);
        Ok(())
    }

    fn end(self) -> Result<()> {
        Ok(())
    }
}

impl<'a> Serializer for &'a mut StructToNode {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = NodeSeqSerializer<'a>;
    type SerializeTuple = ser::Impossible<(), Error>;
    type SerializeTupleStruct = ser::Impossible<(), Error>;
    type SerializeTupleVariant = ser::Impossible<(), Error>;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = ser::Impossible<(), Error>;

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap> {
        Ok(self)
    }
    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<Self::SerializeStruct> {
        Ok(self)
    }
    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq> {
        Ok(NodeSeqSerializer { parent: self })
    }
    fn serialize_bool(self, _v: bool) -> Result<()> {
        Ok(())
    }
    fn serialize_i8(self, _v: i8) -> Result<()> {
        Ok(())
    }
    fn serialize_i16(self, _v: i16) -> Result<()> {
        Ok(())
    }
    fn serialize_i32(self, _v: i32) -> Result<()> {
        Ok(())
    }
    fn serialize_i64(self, _v: i64) -> Result<()> {
        Ok(())
    }
    fn serialize_u8(self, _v: u8) -> Result<()> {
        Ok(())
    }
    fn serialize_u16(self, _v: u16) -> Result<()> {
        Ok(())
    }
    fn serialize_u32(self, _v: u32) -> Result<()> {
        Ok(())
    }
    fn serialize_u64(self, _v: u64) -> Result<()> {
        Ok(())
    }
    fn serialize_f32(self, _v: f32) -> Result<()> {
        Ok(())
    }
    fn serialize_f64(self, _v: f64) -> Result<()> {
        Ok(())
    }
    fn serialize_char(self, _v: char) -> Result<()> {
        Ok(())
    }
    fn serialize_str(self, v: &str) -> Result<()> {
        self.text = Some(v.to_string());
        Ok(())
    }
    fn serialize_bytes(self, _v: &[u8]) -> Result<()> {
        Ok(())
    }
    fn serialize_none(self) -> Result<()> {
        Ok(())
    }
    fn serialize_some<V: ?Sized + Serialize>(self, v: &V) -> Result<()> {
        v.serialize(self)
    }
    fn serialize_unit(self) -> Result<()> {
        Ok(())
    }
    fn serialize_unit_struct(self, _name: &'static str) -> Result<()> {
        Ok(())
    }
    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _idx: u32,
        _variant: &'static str,
    ) -> Result<()> {
        Ok(())
    }
    fn serialize_newtype_struct<V: ?Sized + Serialize>(
        self,
        _name: &'static str,
        v: &V,
    ) -> Result<()> {
        v.serialize(self)
    }
    fn serialize_newtype_variant<V: ?Sized + Serialize>(
        self,
        _name: &'static str,
        _idx: u32,
        _variant: &'static str,
        _v: &V,
    ) -> Result<()> {
        Ok(())
    }
    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple> {
        Err(Error::custom("unsupported tuple"))
    }
    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct> {
        Err(Error::custom("unsupported tuple struct"))
    }
    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _idx: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant> {
        Err(Error::custom("unsupported tuple variant"))
    }
    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _idx: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> {
        Err(Error::custom("unsupported struct variant"))
    }
}

impl<'a> ser::SerializeMap for &'a mut StructToNode {
    type Ok = ();
    type Error = Error;

    fn serialize_key<K: ?Sized + Serialize>(&mut self, key: &K) -> Result<()> {
        self.current_field = Some(to_value_string(key)?);
        Ok(())
    }

    fn serialize_value<V: ?Sized + Serialize>(&mut self, value: &V) -> Result<()> {
        let field = self
            .current_field
            .take()
            .ok_or_else(|| Error::custom("missing struct field"))?;

        if let Some(param_key) = field.strip_prefix('@') {
            if let Some(pv) = to_param_value(value)? {
                self.params.push(Param {
                    key: param_key.to_string(),
                    value: pv,
                });
            }
        } else if field == "$text" || field == "$value" {
            self.text = Some(to_value_string(value)?);
        } else if field == "$footer" {
            self.footer = Some(to_value_string(value)?);
        } else {
            let child = value_to_node(&field, value)?;
            self.children.push(child);
        }
        Ok(())
    }

    fn end(self) -> Result<()> {
        Ok(())
    }
}

impl<'a> ser::SerializeStruct for &'a mut StructToNode {
    type Ok = ();
    type Error = Error;

    fn serialize_field<V: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        value: &V,
    ) -> Result<()> {
        ser::SerializeMap::serialize_key(self, key)?;
        ser::SerializeMap::serialize_value(self, value)
    }

    fn end(self) -> Result<()> {
        ser::SerializeMap::end(self)
    }
}

fn value_to_node<T: ?Sized + Serialize>(name: &str, value: &T) -> Result<Node> {
    if let Ok(text) = to_value_string(value) {
        return Ok(Node::value(name, text));
    }

    let mut st = StructToNode {
        name: name.to_string(),
        params: Vec::new(),
        children: Vec::new(),
        text: None,
        footer: None,
        current_field: None,
    };
    value.serialize(&mut st)?;

    let body = if let Some(text) = st.text {
        NodeBody::Value {
            text,
            footer: st.footer,
        }
    } else if !st.children.is_empty() {
        NodeBody::Container(st.children)
    } else {
        NodeBody::Empty
    };

    Ok(Node {
        name: st.name,
        params: st.params,
        body,
    })
}

fn to_param_value<T: ?Sized + Serialize>(value: &T) -> Result<Option<ParamValue>> {
    struct ParamSerializer;
    impl Serializer for ParamSerializer {
        type Ok = Option<ParamValue>;
        type Error = Error;
        type SerializeSeq = ser::Impossible<Option<ParamValue>, Error>;
        type SerializeTuple = ser::Impossible<Option<ParamValue>, Error>;
        type SerializeTupleStruct = ser::Impossible<Option<ParamValue>, Error>;
        type SerializeTupleVariant = ser::Impossible<Option<ParamValue>, Error>;
        type SerializeMap = ser::Impossible<Option<ParamValue>, Error>;
        type SerializeStruct = ser::Impossible<Option<ParamValue>, Error>;
        type SerializeStructVariant = ser::Impossible<Option<ParamValue>, Error>;

        fn serialize_bool(self, v: bool) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::Enum(v.to_string())))
        }
        fn serialize_i8(self, v: i8) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::String(v.to_string())))
        }
        fn serialize_i16(self, v: i16) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::String(v.to_string())))
        }
        fn serialize_i32(self, v: i32) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::String(v.to_string())))
        }
        fn serialize_i64(self, v: i64) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::String(v.to_string())))
        }
        fn serialize_u8(self, v: u8) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::String(v.to_string())))
        }
        fn serialize_u16(self, v: u16) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::String(v.to_string())))
        }
        fn serialize_u32(self, v: u32) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::String(v.to_string())))
        }
        fn serialize_u64(self, v: u64) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::String(v.to_string())))
        }
        fn serialize_f32(self, v: f32) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::String(v.to_string())))
        }
        fn serialize_f64(self, v: f64) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::String(v.to_string())))
        }
        fn serialize_char(self, v: char) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::String(v.to_string())))
        }
        fn serialize_str(self, v: &str) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::String(v.to_string())))
        }
        fn serialize_bytes(self, _v: &[u8]) -> Result<Option<ParamValue>> {
            Err(Error::custom("unsupported bytes in param"))
        }
        fn serialize_none(self) -> Result<Option<ParamValue>> {
            Ok(None)
        }
        fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> Result<Option<ParamValue>> {
            value.serialize(self)
        }
        fn serialize_unit(self) -> Result<Option<ParamValue>> {
            Ok(None)
        }
        fn serialize_unit_struct(self, _name: &'static str) -> Result<Option<ParamValue>> {
            Ok(None)
        }
        fn serialize_unit_variant(
            self,
            _name: &'static str,
            _idx: u32,
            variant: &'static str,
        ) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::Enum(variant.to_string())))
        }
        fn serialize_newtype_struct<T: ?Sized + Serialize>(
            self,
            _name: &'static str,
            value: &T,
        ) -> Result<Option<ParamValue>> {
            value.serialize(self)
        }
        fn serialize_newtype_variant<T: ?Sized + Serialize>(
            self,
            _name: &'static str,
            _idx: u32,
            variant: &'static str,
            _value: &T,
        ) -> Result<Option<ParamValue>> {
            Ok(Some(ParamValue::Enum(variant.to_string())))
        }
        fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq> {
            Err(Error::custom("cannot serialize seq to param"))
        }
        fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple> {
            Err(Error::custom("cannot serialize tuple to param"))
        }
        fn serialize_tuple_struct(
            self,
            _name: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeTupleStruct> {
            Err(Error::custom("cannot serialize tuple struct to param"))
        }
        fn serialize_tuple_variant(
            self,
            _name: &'static str,
            _idx: u32,
            _variant: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeTupleVariant> {
            Err(Error::custom("cannot serialize tuple variant to param"))
        }
        fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap> {
            Err(Error::custom("cannot serialize map to param"))
        }
        fn serialize_struct(
            self,
            _name: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeStruct> {
            Err(Error::custom("cannot serialize struct to param"))
        }
        fn serialize_struct_variant(
            self,
            _name: &'static str,
            _idx: u32,
            _variant: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeStructVariant> {
            Err(Error::custom("cannot serialize struct variant to param"))
        }
    }

    value.serialize(ParamSerializer)
}
