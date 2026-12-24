//! Minimal Flattened Device Tree helpers used by the SD-SBI boot path.
//!
//! The loader only needs the `/memory` `reg` size so a DTB built for one DRAM
//! capacity cannot silently place SBI firmware past the end of RAM.

pub(super) const FDT_MAGIC: u32 = 0xD00D_FEED;
const FDT_BEGIN_NODE: u32 = 1;
const FDT_END_NODE: u32 = 2;
const FDT_PROP: u32 = 3;
const FDT_NOP: u32 = 4;
const FDT_END: u32 = 9;
const FDT_HEADER_BYTES: usize = 40;

/// Read the first `/memory` bank size from a validated DTB in DRAM.
///
/// Returns `None` when the tree has no usable `memory` node.
pub(super) fn memory_size(dtb_addr: usize, totalsize: usize) -> Option<usize> {
    if totalsize < FDT_HEADER_BYTES {
        return None;
    }
    // SAFETY: Caller validated the FDT header and loaded `totalsize` bytes at `dtb_addr`.
    let blob = unsafe { core::slice::from_raw_parts(dtb_addr as *const u8, totalsize) };
    if blob.len() < FDT_HEADER_BYTES || read_be_u32(blob, 0)? != FDT_MAGIC {
        return None;
    }
    let totalsize = read_be_u32(blob, 4)? as usize;
    let off_struct = read_be_u32(blob, 8)? as usize;
    let off_strings = read_be_u32(blob, 12)? as usize;
    let size_strings = read_be_u32(blob, 32)? as usize;
    let size_struct = read_be_u32(blob, 36)? as usize;
    if totalsize > blob.len()
        || off_struct.checked_add(size_struct)? > totalsize
        || off_strings.checked_add(size_strings)? > totalsize
    {
        return None;
    }

    let structs = blob.get(off_struct..off_struct + size_struct)?;
    let strings = blob.get(off_strings..off_strings + size_strings)?;

    let mut offset = 0usize;
    let mut depth = 0usize;
    let mut address_cells = 2usize;
    let mut size_cells = 1usize;
    let mut in_memory = false;
    let mut memory_reg: Option<&[u8]> = None;

    while offset + 4 <= structs.len() {
        let token = read_be_u32(structs, offset)?;
        offset += 4;
        match token {
            FDT_NOP => {}
            FDT_BEGIN_NODE => {
                let name = read_cstr(structs, offset)?;
                // FDT node names are NUL-terminated and 4-byte aligned.
                offset = align4(offset.checked_add(name.len() + 1)?);
                depth += 1;
                in_memory = depth == 2 && (name == "memory" || name.starts_with("memory@"));
            }
            FDT_END_NODE => {
                if depth == 2 {
                    in_memory = false;
                }
                depth = depth.saturating_sub(1);
            }
            FDT_PROP => {
                let len = read_be_u32(structs, offset)? as usize;
                let nameoff = read_be_u32(structs, offset + 4)? as usize;
                offset += 8;
                let data = structs.get(offset..offset.checked_add(len)?)?;
                offset = align4(offset.checked_add(len)?);
                let name = read_cstr(strings, nameoff)?;
                if depth == 1 {
                    if name == "#address-cells" && len == 4 {
                        address_cells = read_be_u32(data, 0)? as usize;
                    } else if name == "#size-cells" && len == 4 {
                        size_cells = read_be_u32(data, 0)? as usize;
                    }
                } else if in_memory && name == "reg" {
                    memory_reg = Some(data);
                }
            }
            FDT_END => break,
            _ => return None,
        }
    }

    let reg = memory_reg?;
    let cell_bytes = address_cells.checked_add(size_cells)?.checked_mul(4)?;
    if cell_bytes == 0 || reg.len() < cell_bytes || size_cells == 0 || size_cells > 2 {
        return None;
    }
    let size_offset = address_cells.checked_mul(4)?;
    let size_bytes = reg.get(size_offset..size_offset + size_cells * 4)?;
    let mut value = 0usize;
    for i in 0..size_cells {
        value = value
            .checked_shl(32)?
            .checked_add(read_be_u32(size_bytes, i * 4)? as usize)?;
    }
    Some(value)
}

fn read_be_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_cstr(bytes: &[u8], offset: usize) -> Option<&str> {
    let tail = bytes.get(offset..)?;
    let end = tail.iter().position(|&b| b == 0)?;
    core::str::from_utf8(&tail[..end]).ok()
}

const fn align4(value: usize) -> usize {
    (value + 3) & !3
}
