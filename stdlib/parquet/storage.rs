// SPDX-License-Identifier: GPL-3.0-only
//! Native storage adapter for typed Parquet rows on already managed files.
//! The caller owns the destination transaction and verifies its manifest.
use crate::{
    browser::{self, Decoder},
    rv__Catalog as Catalog, rv__Cell as Cell, rv__Kind as Kind, writer, Field,
};
use rustv_std::{block_on, RvList};
use std::{fs::File, path::Path, sync::Arc};

pub struct Schema {
    columns: RvList<Field>,
    identity: String,
}

impl std::fmt::Debug for Schema {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list()
            .entries(self.columns.as_slice().iter().map(|field| &field.p_name))
            .finish()
    }
}

impl PartialEq for Schema {
    fn eq(&self, other: &Self) -> bool {
        self.identity == other.identity
    }
}

pub struct Record {
    schema: Arc<Schema>,
    cells: RvList<Cell>,
    complete: bool,
}

impl Record {
    pub fn text(&self, name: &str) -> Result<&str, String> {
        let i = self
            .schema
            .columns
            .as_slice()
            .iter()
            .position(|f| f.p_name == name)
            .ok_or_else(|| format!("lacks column {name}"))?;
        if !matches!(self.schema.columns.as_slice()[i].p_kind, Kind::v_SmallText) {
            return Err(format!("column {name} is not a UTF-8 string"));
        }
        match &self.cells.as_slice()[i] {
            Cell::v_String(s) => Ok(s),
            _ => Err(format!("column {name} is null or unavailable")),
        }
    }
}

impl Record {
    pub fn same_data(&self, other: &Self) -> bool {
        self.complete
            && other.complete
            && self.schema == other.schema
            && block_on(crate::rv__same_cells(
                self.cells.clone(),
                other.cells.clone(),
            ))
    }
}

pub struct Reader {
    file: File,
    catalog: Catalog,
    schema: Arc<Schema>,
    selected: Vec<usize>,
    decoder: Decoder,
    group: usize,
    row: u64,
}

impl Reader {
    pub fn open(path: &Path) -> Result<Self, String> {
        let mut file = browser::open(path).map_err(|e| e.to_string())?;
        let catalog = browser::catalog(&mut file).map_err(|e| e.to_string())?;
        let (columns, identity) = block_on(crate::rv__storage_schema(catalog.p_fields.clone()))?;
        let selected = (0..columns.as_slice().len()).collect();
        Ok(Self {
            file,
            catalog,
            schema: Arc::new(Schema { columns, identity }),
            selected,
            decoder: Decoder::default(),
            group: 0,
            row: 0,
        })
    }

    pub fn schema(&self) -> Arc<Schema> {
        Arc::clone(&self.schema)
    }

    pub fn rows(&self) -> u64 {
        self.catalog.p_rows
    }

    pub fn property(&self, key: &str) -> Result<Option<&str>, String> {
        let mut found = self
            .catalog
            .p_properties
            .as_slice()
            .iter()
            .filter(|(k, _)| k == key);
        let first = found.next().map(|(_, value)| value.as_str());
        if found.next().is_some() {
            return Err(format!("duplicate Parquet property {key}"));
        }
        Ok(first)
    }

    pub fn project_text(mut self, names: &[&str]) -> Result<Self, String> {
        let keys = RvList::from_vec(names.iter().map(|s| s.to_string()).collect());
        let indices = block_on(crate::rv__required(self.catalog.p_fields.clone(), keys))?;
        self.selected = indices.elements().map(|i| i as usize).collect();
        self.selected.sort_unstable();
        self.selected.dedup();
        Ok(self)
    }

    fn read(&mut self) -> Result<Record, String> {
        let fields = self.catalog.p_fields.as_slice();
        let group = &self.catalog.p_groups.as_slice()[self.group];
        let mut cells = vec![Cell::v_Empty; fields.len()];
        for &i in &self.selected {
            let values = self
                .decoder
                .read_column(&mut self.file, &fields[i], group, self.row, self.row + 1)
                .map_err(|e| e.to_string())?;
            let value = values.as_slice().first().ok_or("missing Parquet row")?;
            cells[i] = block_on(crate::rv__storage_cell(value.clone()))?;
        }
        Ok(Record {
            schema: self.schema(),
            cells: RvList::from_vec(cells),
            complete: self.selected.len() == fields.len(),
        })
    }
}

impl Iterator for Reader {
    type Item = Result<Record, String>;
    fn next(&mut self) -> Option<Self::Item> {
        while let Some(group) = self.catalog.p_groups.as_slice().get(self.group) {
            if self.row < group.p_rows {
                let record = self.read();
                self.row += 1;
                return Some(record);
            }
            self.group += 1;
            self.row = 0;
        }
        None
    }
}

// Each repository row can be large. Finish its row group before opening
// the next source. Return the file to the caller for sync and publication.
pub struct Writer {
    core: writer::Writer<File>,
    schema: Arc<Schema>,
    entry: (String, String),
}

impl Writer {
    pub fn new(file: File, schema: Arc<Schema>, key: &str, value: &str) -> Result<Self, String> {
        let core = writer::Writer::new(file, schema.columns.clone()).map_err(|e| e.to_string())?;
        Ok(Self {
            core,
            schema,
            entry: (key.into(), value.into()),
        })
    }
    pub fn write(&mut self, row: Record) -> Result<(), String> {
        if !row.complete || row.schema != self.schema {
            return Err("cannot write a projected or incompatible Parquet record".into());
        }
        self.core
            .group(vec![Cell::v_Children(row.cells)])
            .map_err(|e| e.to_string())
    }
    pub fn finish(self) -> Result<File, String> {
        self.core
            .finish_with(RvList::from_vec(vec![self.entry]))
            .map_err(|e| e.to_string())
    }
}
