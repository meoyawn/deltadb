// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::rope::Rope<delta_collections::allocator::ArcAllocator>>::last_newline_offset
// Address: 0x1052036bc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19last_newline_offsetCsd3o7nXBhynO_6thread(mut a0: *mut i64, mut a1: u64, mut a2: u64) -> u64 // early-return, return-dupe
{
  let mut v1: i64; // x1 | x23
  let mut v2: *mut u8; // x9
  let mut v3: u64; // x1 | x20 | x22
  let mut v4: u64; // x1 | x20 | x21 | x22
  let mut v5: u64; // x11 | x8
  let mut v6: u64; // x10 | x11 | x8
  let mut v7: u64; // x12
  let mut v8: u32; // w8
  let mut v9: u16; // q0
  let mut v10: u16; // q0
  let mut v11: u16; // q0
  let mut v12: [u8; 8]; // q0 | stack - 0x1e0 | stack - 0x1f0 | stack - 0x200 | x8 | x9
  let mut v13: i64; // stack - 0x58 | x8
  let mut v14: [u8; 16]; // q0 | stack - 0x1e0 | stack - 0x1f0 | stack - 0x200 | w8
  let mut v15: i64; // x1 | x23
  let mut v16: [u8; 8]; // stack - 0x200 | x8
  let mut v17: *mut i64; // stack - 0x1f8 | x10 | x8 | x9
  let mut v18: u64; // x10 | x13
  let mut v19: u64; // x10 | x12
  let mut v20: *mut u8; // x10 | x12
  let mut v21: *mut u8; // x10 | x12
  let mut v22: i64; // x12 | x22
  let mut v23: u64; // x19
  let mut v24: u16; // h0
  let mut v25: u32; // s0
  let mut v26: [u8; 6]; // d0
  let mut v27: [u8; 16]; // d0 | q0
  let mut v28: [u8; 16]; // d0 | q0
  let mut v29: [u8; 16]; // d0 | q0
  let mut v30: [u8; 16]; // b4 | d4 | h4 | q4 | s4
  let mut v31: *mut i64; // stack - 0x1f8 | x10 | x8
  let mut v32: [u8; 16]; // q0 | stack - 0x1e0 | stack - 0x1f0 | stack - 0x200
  let mut v33: u32; // stack - 0x1d0
  
  v8 = *((*a0 + 0x20) as *mut u32);
  v33 = 0;
  v12._0_16_ = ZEXT816(0);
  v14._0_16_ = v12._0_16_; // branch-flip
  v32._0_16_ = v12._0_16_;
  if v8 != 0 {
    v22 = v8 as u64 * 0x38;
    v15 = *a0 + 0x28;
    loop {
      v1 = v15 + 0x38;
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v12,v15,1);
      v22 -= 0x38;
      v15 = v1;
      if !(v22 != 0) {
        break;
      }
    }
    v16 = v12._0_8_;
  }
  else {
    v16 = 0;
  }
  v3 = v16 as u64;
  if a1 <= (v16 as u64) {
    v3 = a1;
  }
  if a2 <= (v16 as u64) {
    v16 = a2 as [u8; 8];
  }
  v4 = v16 as u64;
  if (v16 as u64) <= v3 {
    v4 = v3;
  }
  if (v16 as u64) <= a1 {
    return 0;
  }
  v17 = a0[4] as *mut i64;
  if a0[1] != 0 { // branch-flip
    if v17 != core::ptr::null_mut__ {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090e660f,0x5b,0x1098a5d68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v12._0_8_ = 0;
    v17 = &mut a0[1];
  }
  else {
    v12._0_8_ = 1;
    if v17 == core::ptr::null_mut__ {
      v12._0_8_ = 2;
    }
  }
  v14._8_4_ = 0;
  v14._0_8_ = a0 as u64;
  v31 = v17;
  v13 = v4 - 1;
  __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECsd3o7nXBhynO_6thread(v12,&mut v13,1);
  loop {
    if v14._8_4_ == 0 {
      return 0;
    }
    v17 = *(&mut v14[(v14._8_4_ as u32) as u64 * 0x18 + -8] as *mut *mut i64);
    if *v17 != 1 {
      return 0;
    }
    v18 = *(&mut v14[(v14._8_4_ as u32) as u64 * 0x18] as *mut u64);
    if *(&mut v17[0xe3] as *mut u32) <= v18 {
      return 0;
    }
    v23 = *(&mut v14[(v14._8_4_ as u32) as u64 * 0x18 + 8] as *mut u64);
    v19 = *((v17 as i64 + v18 * 0x84 + 0x71c) as *mut u32) as u64;
    if v23 + v19 <= v3 {
      break;
    }
    v5 = 0;
    if v23 <= v3 {
      v5 = v3 - v23;
    }
    v6 = v19;
    if v5 <= v19 {
      v6 = v5;
    }
    v7 = 0;
    if v23 <= v4 {
      v7 = v4 - v23;
    }
    if v7 <= v19 {
      v19 = v7;
    }
    if v5 < v19 {
      v22 = v18 * 0x84 + 0x720;
      v2 = (v17 as i64 + v6 + v22) as *mut u8;
      v20 = (v17 as i64 + v19 + v22) as *mut u8;
      v18 = v19 - v6;
      if 0x10 <= v18 { // branch-flip
        v24 = CONCAT11(-(v20[-0xf] == b'\n'),-(v20[-0x10] == b'\n'));
        v25 = CONCAT13(-(v20[-0xd] == b'\n'),CONCAT12(-(v20[-0xe] == b'\n'),v24));
        v26 = CONCAT15(-(v20[-0xb] == b'\n'),CONCAT14(-(v20[-0xc] == b'\n'),v25));
        v27._0_8_ = CONCAT17(-(v20[-9] == b'\n'),CONCAT16(-(v20[-10] == b'\n'),v26));
        v27[8] = -(v20[-8] == b'\n');
        v27[9] = -(v20[-7] == b'\n');
        v27[10] = -(v20[-6] == b'\n');
        v27[0xb] = -(v20[-5] == b'\n');
        v27[0xc] = -(v20[-4] == b'\n');
        v27[0xd] = -(v20[-3] == b'\n');
        v27[0xe] = -(v20[-2] == b'\n');
        v27[0xf] = -(v20[-1] == b'\n');
        v11 = CONCAT11(v27[9],v27[8]);
        v10 = CONCAT11(v27[0xb],v27[10]);
        v9 = CONCAT11(v27[0xd],v27[0xc]);
        if CONCAT17((SUB162(v27._0_16_,0xe) >> 4) as u8,CONCAT16((v9 >> 4) as u8,CONCAT15((v10 >> 4) as u8,CONCAT14((v11 >> 4) as u8,CONCAT13((((v27._0_8_ as u64) >> 0x34) as u16) as u8,CONCAT12((((v26 as [u8; 6]) >> 0x24) as u16) as u8,CONCAT11((((v25 as u32) >> 0x14) as u16) as u8,(v24 >> 4) as u8))))))) & 0x8888888888888888 != 0 {
          return 1;
        }
        v21 = (v20 as u64 & 0xfffffffffffffff0) as *mut u8;
        v22 = v19 - (v20 as u64 & 0xf);
        v20 = v21;
        if (v18 <= 0x3f || ((v22 - (v6 + 0x40)) as i64) < 0) == (v18 > 0x3f && SBORROW8(v22,v6 + 0x40)) {
          loop {
            v21 = &mut v20[-0x40];
            v30[0] = -(v20[-0x30] == b'\n') | -(*v21 == b'\n') | -(v20[-0x20] == b'\n') | -(v20[-0x10] == b'\n');
            v30[1] = -(v20[-0x2f] == b'\n') | -(v20[-0x3f] == b'\n') | -(v20[-0x1f] == b'\n') | -(v20[-0xf] == b'\n');
            v30[2] = -(v20[-0x2e] == b'\n') | -(v20[-0x3e] == b'\n') | -(v20[-0x1e] == b'\n') | -(v20[-0xe] == b'\n');
            v30[3] = -(v20[-0x2d] == b'\n') | -(v20[-0x3d] == b'\n') | -(v20[-0x1d] == b'\n') | -(v20[-0xd] == b'\n');
            v30[4] = -(v20[-0x2c] == b'\n') | -(v20[-0x3c] == b'\n') | -(v20[-0x1c] == b'\n') | -(v20[-0xc] == b'\n');
            v30[5] = -(v20[-0x2b] == b'\n') | -(v20[-0x3b] == b'\n') | -(v20[-0x1b] == b'\n') | -(v20[-0xb] == b'\n');
            v30[6] = -(v20[-0x2a] == b'\n') | -(v20[-0x3a] == b'\n') | -(v20[-0x1a] == b'\n') | -(v20[-10] == b'\n');
            v30[7] = -(v20[-0x29] == b'\n') | -(v20[-0x39] == b'\n') | -(v20[-0x19] == b'\n') | -(v20[-9] == b'\n');
            v30[8] = -(v20[-0x28] == b'\n') | -(v20[-0x38] == b'\n') | -(v20[-0x18] == b'\n') | -(v20[-8] == b'\n');
            v30[9] = -(v20[-0x27] == b'\n') | -(v20[-0x37] == b'\n') | -(v20[-0x17] == b'\n') | -(v20[-7] == b'\n');
            v30[10] = -(v20[-0x26] == b'\n') | -(v20[-0x36] == b'\n') | -(v20[-0x16] == b'\n') | -(v20[-6] == b'\n');
            v30[0xb] = -(v20[-0x25] == b'\n') | -(v20[-0x35] == b'\n') | -(v20[-0x15] == b'\n') | -(v20[-5] == b'\n');
            v30[0xc] = -(v20[-0x24] == b'\n') | -(v20[-0x34] == b'\n') | -(v20[-0x14] == b'\n') | -(v20[-4] == b'\n');
            v30[0xd] = -(v20[-0x23] == b'\n') | -(v20[-0x33] == b'\n') | -(v20[-0x13] == b'\n') | -(v20[-3] == b'\n');
            v30[0xe] = -(v20[-0x22] == b'\n') | -(v20[-0x32] == b'\n') | -(v20[-0x12] == b'\n') | -(v20[-2] == b'\n');
            v30[0xf] = -(v20[-0x21] == b'\n') | -(v20[-0x31] == b'\n') | -(v20[-0x11] == b'\n') | -(v20[-1] == b'\n');
            if SUB168(NEON_umaxp(v30._0_16_,v30._0_16_,1),0) != 0 {
              return 1;
            }
            v20 = v21;
            if !(&mut v2[0x40] <= v21) {
              break;
            }
          }
        }
        while &mut v2[0x10] <= v21 {
          v24 = CONCAT11(-(v21[-0xf] == b'\n'),-(v21[-0x10] == b'\n'));
          v25 = CONCAT13(-(v21[-0xd] == b'\n'),CONCAT12(-(v21[-0xe] == b'\n'),v24));
          v26 = CONCAT15(-(v21[-0xb] == b'\n'),CONCAT14(-(v21[-0xc] == b'\n'),v25));
          v28._0_8_ = CONCAT17(-(v21[-9] == b'\n'),CONCAT16(-(v21[-10] == b'\n'),v26));
          v28[8] = -(v21[-8] == b'\n');
          v28[9] = -(v21[-7] == b'\n');
          v28[10] = -(v21[-6] == b'\n');
          v28[0xb] = -(v21[-5] == b'\n');
          v28[0xc] = -(v21[-4] == b'\n');
          v28[0xd] = -(v21[-3] == b'\n');
          v28[0xe] = -(v21[-2] == b'\n');
          v28[0xf] = -(v21[-1] == b'\n');
          v11 = CONCAT11(v28[9],v28[8]);
          v10 = CONCAT11(v28[0xb],v28[10]);
          v9 = CONCAT11(v28[0xd],v28[0xc]);
          v21 = &mut v21[-0x10];
          if CONCAT17((SUB162(v28._0_16_,0xe) >> 4) as u8,CONCAT16((v9 >> 4) as u8,CONCAT15((v10 >> 4) as u8,CONCAT14((v11 >> 4) as u8,CONCAT13((((v28._0_8_ as u64) >> 0x34) as u16) as u8,CONCAT12((((v26 as [u8; 6]) >> 0x24) as u16) as u8,CONCAT11((((v25 as u32) >> 0x14) as u16) as u8,(v24 >> 4) as u8))))))) & 0x8888888888888888 != 0 {
            return 1;
          }
        }
        if v2 < v21 {
          v24 = CONCAT11(-(v2[1] == b'\n'),-(*v2 == b'\n'));
          v25 = CONCAT13(-(v2[3] == b'\n'),CONCAT12(-(v2[2] == b'\n'),v24));
          v26 = CONCAT15(-(v2[5] == b'\n'),CONCAT14(-(v2[4] == b'\n'),v25));
          v29._0_8_ = CONCAT17(-(v2[7] == b'\n'),CONCAT16(-(v2[6] == b'\n'),v26));
          v29[8] = -(v2[8] == b'\n');
          v29[9] = -(v2[9] == b'\n');
          v29[10] = -(v2[10] == b'\n');
          v29[0xb] = -(v2[0xb] == b'\n');
          v29[0xc] = -(v2[0xc] == b'\n');
          v29[0xd] = -(v2[0xd] == b'\n');
          v29[0xe] = -(v2[0xe] == b'\n');
          v29[0xf] = -(v2[0xf] == b'\n');
          v11 = CONCAT11(v29[9],v29[8]);
          v10 = CONCAT11(v29[0xb],v29[10]);
          v9 = CONCAT11(v29[0xd],v29[0xc]);
          if CONCAT17((SUB162(v29._0_16_,0xe) >> 4) as u8,CONCAT16((v9 >> 4) as u8,CONCAT15((v10 >> 4) as u8,CONCAT14((v11 >> 4) as u8,CONCAT13((((v29._0_8_ as u64) >> 0x34) as u16) as u8,CONCAT12((((v26 as [u8; 6]) >> 0x24) as u16) as u8,CONCAT11((((v25 as u32) >> 0x14) as u16) as u8,(v24 >> 4) as u8))))))) & 0x8888888888888888 != 0 {
            return 1;
          }
        }
      }
      else {
        while v2 < v20 {
          v20 = &mut v20[-1];
          if *v20 == b'\n' {
            return 1;
          }
        }
      }
    }
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE4prevCsd3o7nXBhynO_6thread(v12);
    if v23 == 0 {
      return 0;
    }
  }
  return 0;
}
