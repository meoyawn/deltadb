// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::thread_metadata_search::ThreadMetadataSearch>::matches_query
// Address: 0x100676e98; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMNtCs8hsSsqM5tuH_9delta_app22thread_metadata_searchNtB2_20ThreadMetadataSearch13matches_query(unsigned long a0,unsigned long a1,unsigned long a2)
{
  unsigned long v1; // tmp
  char v2 [120]; // stack - 0xe8
  long *v3; // stack - 0x70 | x22 | x23 | x9
  unsigned long v4; // x0 | x19
  long *v5; // stack - 0x70 | x22 | x23
  long *v6; // x23
  long *v7; // x23
  unsigned long v8; // x24
  long v9; // d0 | stack - 0x58 | x1 | x21
  long v10; // d0 | x1
  long v11; // stack - 0x68 | x20
  long v12; // stack - 0x58 | x21
  
  __RNvXs_NtCs8hsSsqM5tuH_9delta_app22thread_metadata_searchNtB4_16MetadataDocumentINtNtCs8Mbv00yxnRz_4core7convert4FromRNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadE4from(v2);
  __RNvNtCs8hsSsqM5tuH_9delta_app22thread_metadata_search15search_document(&v3,v2);
  v4 = __RNvMNtCs5yj3heXl1W2_12delta_common4bm25NtB2_14SearchDocument11matches_all(&v3,a1,a2);
  if (v11) {
    if (v12) {
      v6 = &v3[1];
      v9 = *v3;
      v8 = CONCAT17(-(0 <= v9),CONCAT16(-('\0' <= (char)((unsigned long)v9 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v9 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v9 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v9 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v9 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v9 >> 8)),-('\0' <= (char)v9)))))))) & 0x8080808080808080;
      v5 = v3;
      v9 = v12;
      do {
        while (!v8) {
          v7 = &v6[1];
          v10 = *v6;
          v5 = &v5[-0x20];
          v8 = CONCAT17(-(0 <= v10),CONCAT16(-('\0' <= (char)((unsigned long)v10 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v10 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v10 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v10 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v10 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v10 >> 8)),-('\0' <= (char)v10)))))))) & 0x8080808080808080;
          v6 = v7;
        }
        v1 = (v8 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v8 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v1 = LZCOUNT(v1 >> 0x20 | v1 << 0x20) & 0x78;
        v10 = *(long *)((long)v5 + v1 * -4 + -0x20);
        if (v10)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)((long)v5 + v1 * -4 + -0x18),v10,1);
        v8 = v8 - 1 & v8;
        v9 -= 1;
      } while (v9);
    }
    v9 = v11 * 0x21 + 0x29;
    if (v9)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&v3[v11 * -4 + -4],v9,8);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app22thread_metadata_search16MetadataDocumentEBF_(v2);
  return v4;
}
