use bytes::BytesMut;

// Tries to parse one complete RESP array from the buffer.
// Returns Some(args) if successful, None if we need more data.
pub fn parse_resp(buf: &mut BytesMut) -> Option<Vec<String>> {
    let input = std::str::from_utf8(buf).ok()?;

    if !input.starts_with('*') {
        return None;
    }

    let mut lines = input.split("\r\n");
    
    // First line: *<count>
    let count: usize = lines.next()?.trim_start_matches('*').parse().ok()?;
    let mut args = Vec::with_capacity(count);

    for _ in 0..count {
        // $<len>
        let len_line = lines.next()?;
        if !len_line.starts_with('$') { return None; }
        let _len: usize = len_line.trim_start_matches('$').parse().ok()?;

        // <value>
        let value = lines.next()?;
        args.push(value.to_string());
    }

    // Only consume from buffer if we got everything we needed
    if args.len() == count {
        buf.clear();
        Some(args)
    } else {
        None
    }
}