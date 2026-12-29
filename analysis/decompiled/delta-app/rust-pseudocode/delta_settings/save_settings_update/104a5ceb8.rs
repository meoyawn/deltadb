// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::save_settings_update
// Address: 0x104a5ceb8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings20save_settings_update(mut a0: u64, mut a1: u64, mut a2: *mut ()) -> u64
{
  let mut v1: u64; // tmp
  let mut v2: u64; // x12
  let mut v3: i64; // stack - 0xb0 | x8
  let mut v4: u64; // stack - 0x88 | x0 | x21
  let mut v5: u64; // stack - 0x78
  let mut v6: *mut u64; // stack - 0x68 | x8
  let mut v7: i64; // tmp_ldxn | x22 | x8
  let mut v8: u64; // x9
  let mut v9: i64; // x10
  let mut v10: u64; // x11
  let mut v11: i64; // x13
  let mut v12: u64; // d2
  let mut v13: i64; // stack - 0xa8 | x0 | x9
  let mut v14: u64; // stack - 0x80 | x1 | x20
  let mut v15: u64; // stack - 0x70 | x19
  let mut v16: *mut u8; // sp | stack - 0x60
  let mut v17: *mut u64; // stack - 0x58 | x8
  
  if *((a2 as i64 + 0x408) as *mut i64) != 0 {
    v7 = 0;
    v8 = *((a2 as i64 + 0x3f8) as *mut u64);
    v9 = *((a2 as i64 + 0x3f0) as *mut i64);
    v10 = v8 & 0xdc302396a8f106eb;
    v12 = *((v9 + v10) as *mut u64);
    v2 = CONCAT17(-(((v12 as u64) >> 0x38) as u8 == b'n'),CONCAT16(-(((v12 as u64) >> 0x30) as u8 == b'n'),CONCAT15(-(((v12 as u64) >> 0x28) as u8 == b'n'),CONCAT14(-(((v12 as u64) >> 0x20) as u8 == b'n'),CONCAT13(-(((v12 as u64) >> 0x18) as u8 == b'n'),CONCAT12(-(((v12 as u64) >> 0x10) as u8 == b'n'),CONCAT11(-(((v12 as u64) >> 8) as u8 == b'n'),-(v12 as u8 == b'n'))))))));
    loop {
      v2 &= 0x8080808080808080;
      while v2 != 0 {
        v1 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v11 = v9 + (v10 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v8) * -0x20;
        if *((v11 + -0x18) as *mut i64) == -0x23cfdc69570ef915 && *((v11 + -0x20) as *mut i64) == 0xf31ebd8273f576b {
          v7 = *((v11 + -0x10) as *mut i64);
          (**((*((v11 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v7);
          if v13 != -0x23cfdc69570ef915 || v3 != 0xf31ebd8273f576b { // branch-flip
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
          }
          else {
            __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3,v7 + 0x18);
            v5 = 0;
            v6 = &mut v4;
            v17 = &mut v5;
            v4 = a0;
            v14 = a1;
            v16 = &mut v3;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,&mut v3,_delta_settings::settings_document::SettingsStore_n__,0x30,&mut v6,0x109875318);
            if v5 & 1 != 0 {
              __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
              if v13 != -1 {
                v7 = *((v13 + 8) as *mut i64);
                *((v13 + 8) as *mut i64) = v7 + -1;
                LORelease();
                if v7 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,0x50,8);
                }
              }
              return v15;
            }
          }
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109875340); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v2 = v2 - 1 & v2;
      }
      if NEON_umaxv(CONCAT17(-(((v12 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v12 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v12 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v12 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v12 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v12 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v12 as u64) >> 8) as u8 == 0xff),-(v12 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v7 += 8;
      v10 = v10 + v7 & v8;
      v12 = *((v9 + v10) as *mut u64);
      v2 = CONCAT17(-(((v12 as u64) >> 0x38) as u8 == b'n'),CONCAT16(-(((v12 as u64) >> 0x30) as u8 == b'n'),CONCAT15(-(((v12 as u64) >> 0x28) as u8 == b'n'),CONCAT14(-(((v12 as u64) >> 0x20) as u8 == b'n'),CONCAT13(-(((v12 as u64) >> 0x18) as u8 == b'n'),CONCAT12(-(((v12 as u64) >> 0x10) as u8 == b'n'),CONCAT11(-(((v12 as u64) >> 8) as u8 == b'n'),-(v12 as u8 == b'n'))))))));
    }
  }
  return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(_settings_persistence_is_unavailable_,0x23); // tail-call
}
