// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::thread_metadata_search::ThreadMetadataSearch>::matches_query
// Address: 0x100676e98; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app22thread_metadata_searchNtB2_20ThreadMetadataSearch13matches_query(mut a0: u64, mut a1: u64, mut a2: u64) -> u64
{
  let mut v1: u64; // tmp
  let mut v2: [u8; 120]; // stack - 0xe8
  let mut v3: *mut i64; // stack - 0x70 | x22 | x23 | x9
  let mut v4: u64; // x0 | x19
  let mut v5: *mut i64; // stack - 0x70 | x22 | x23
  let mut v6: *mut i64; // x23
  let mut v7: *mut i64; // x23
  let mut v8: u64; // x24
  let mut v9: i64; // d0 | stack - 0x58 | x1 | x21
  let mut v10: i64; // d0 | x1
  let mut v11: i64; // stack - 0x68 | x20
  let mut v12: i64; // stack - 0x58 | x21
  
  __RNvXs_NtCs8hsSsqM5tuH_9delta_app22thread_metadata_searchNtB4_16MetadataDocumentINtNtCs8Mbv00yxnRz_4core7convert4FromRNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadE4from(v2);
  __RNvNtCs8hsSsqM5tuH_9delta_app22thread_metadata_search15search_document(&mut v3,v2);
  v4 = __RNvMNtCs5yj3heXl1W2_12delta_common4bm25NtB2_14SearchDocument11matches_all(&mut v3,a1,a2);
  if v11 != 0 {
    if v12 != 0 {
      v6 = &mut v3[1];
      v9 = *v3;
      v8 = CONCAT17(-(0 <= v9),CONCAT16(-(b'\0' <= (((v9 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v9 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v9 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v9 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v9 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v9 as u64) >> 8) as u8)),-(b'\0' <= (v9 as u8))))))))) & 0x8080808080808080;
      v5 = v3;
      v9 = v12;
      loop {
        while v8 == 0 {
          v7 = &mut v6[1];
          v10 = *v6;
          v5 = &mut v5[-0x20];
          v8 = CONCAT17(-(0 <= v10),CONCAT16(-(b'\0' <= (((v10 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v10 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v10 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v10 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v10 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v10 as u64) >> 8) as u8)),-(b'\0' <= (v10 as u8))))))))) & 0x8080808080808080;
          v6 = v7;
        }
        v1 = (v8 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v8 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v1 = LZCOUNT(v1 >> 0x20 | v1 << 0x20) & 0x78;
        v10 = *((v5 as i64 + v1 * -4 + -0x20) as *mut i64);
        if v10 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v5 as i64 + v1 * -4 + -0x18) as *mut u64),v10,1);
        }
        v8 = v8 - 1 & v8;
        v9 -= 1;
        if !(v9 != 0) {
          break;
        }
      }
    }
    v9 = v11 * 0x21 + 0x29;
    if v9 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v3[v11 * -4 + -4],v9,8);
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app22thread_metadata_search16MetadataDocumentEBF_(v2);
  return v4;
}
