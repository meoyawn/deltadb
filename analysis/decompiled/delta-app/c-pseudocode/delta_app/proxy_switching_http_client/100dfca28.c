// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::proxy_switching_http_client::is_open_ai_compaction
// Address: 0x100dfca28; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCs8hsSsqM5tuH_9delta_app27proxy_switching_http_client21is_open_ai_compaction(void *a0) // early-return x4
{
  long *v1; // x19 | x8 | x9
  unsigned char v2; // stack - 0x11c | stack - 0xe0 | tmpzr | w23 | w24 | w25 | w9 | zr
  unsigned short v3; // w3
  bool v4; // tmp
  unsigned long v5; // stack - 0x88 | x8
  unsigned char v6; // stack - 0xe0 | w23
  long v7 [4]; // stack - 0x80 | x9
  void *v8; // stack - 0xa8 | x0 | x24 | x25 | x26 | x8
  unsigned long v9; // stack - 0xc8 | x0 | x19 | x20 | x28
  unsigned long v10; // stack - 0x110 | stack - 0x118 | stack - 0xa0 | x21 | x25 | x26 | x3 | x8
  long v11; // stack - 0xc0 | x20 | x22 | x27 | x8 | x9
  long *v12; // stack - 0xd8 | x0 | x19 | x20 | x9
  unsigned long v13; // x21 | x3 | x8
  bool v14; // w22 | zr
  unsigned int v15; // w23
  unsigned int v16; // w23
  unsigned int v17; // w23
  void *v18; // x24
  unsigned char v19; // stack - 0x11c | tmpzr | w24 | w25 | zr
  unsigned long v20; // stack - 0x110 | stack - 0x118 | stack - 0xa0 | x25 | x26 | x3
  unsigned long v21; // x26
  unsigned long v22; // x28
  unsigned __int128 v23; // x1:x0
  unsigned __int128 v24; // x1:x0
  long *v25; // stack - 0x108 | stack - 0xd8 | x23 | x9
  unsigned long v26; // stack - 0x100 | x8
  unsigned long v27; // stack - 0x98 | stack - 0xf8 | x8
  long v28; // stack - 0xd0 | stack - 0xf0 | x11 | x8
  long v29; // stack - 0xb0 | stack - 0xe8 | x10 | x8
  undefined7 v30; // stack - 0xdf
  long *v31; // stack - 0xd8 | x0 | x19 | x20 | x9
  long v32; // stack - 0xd0 | x11
  unsigned long v33; // stack - 0xc8 | x28
  long v34; // stack - 0xc0 | x27 | x9
  char v35; // stack - 0xb8 | w8
  undefined7 v36; // stack - 0xb7
  long v37; // stack - 0xb0 | x10
  void *v38; // stack - 0xa8 | x0 | x24 | x26
  unsigned long v39; // stack - 0x110 | stack - 0xa0 | x25 | x26
  unsigned long v40; // stack - 0x98 | x8
  unsigned short v41; // stack - 0x90
  
  if (((char *)a0)[0xb8] != '\x02')
    return 0;
  v13 = ((unsigned long *)a0)[0x14];
  if ((v13) || (((char *)a0)[0x60])) {
    v3 = ((unsigned short *)a0)[0x58];
    v10 = v3;
    v12 = ((long **)a0)[0x13];
    if (v3 == 0xffff) {
      v10 = v13;
      if (v13 <= 1)
        v10 = 1;
      v1 = &dat_107811141;
      if (v13)
        v1 = v12;
      v12 = v1;
      v13 = v10;
      goto label_100dfcaf0;
    }
    if (v3) { // branch-flip
      if (v13 <= v10) { // branch-flip
        if ((v12) && (v13 == v10)) {
label_100dfcaf0:
          if (v13 != 0x14) { // branch-flip
            if (v13 != 0xc) // branch-flip
              v19 = 0;
            else {
              v19 = *v12 == 0x74656c706d6f632f && *(int *)&v12[1] == 0x736e6f69;
            }
          }
          else {
            v19 = 0;
            if (*v12 == 0x74656c706d6f632f && v12[1] == 0x6d6f632f736e6f69)
              v19 = *(int *)&v12[2] == 0x74636170;
          }
          goto label_100dfcb74;
        }
      }
      else if ('\xc0' <= ((char *)v12)[v10]) {
        v13 = v10;
        goto label_100dfcaf0;
      }
    }
    else if (v12) {
      v19 = 0;
      v12 = &dat_107811141;
      v13 = 1;
      goto label_100dfcb74;
    }
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v12,v13,0,v10,0x10955ff50);
    v38 = v18;
    v39 = v21;
    v33 = v22;
label_100dfcc8c:
    v16 = v15;
    v11 = 0;
    v9 = v33;
label_100dfcc90:
    if ((v16) || (v39)) {
      v8 = v38;
      v20 = v39;
      if ((int)v10 != 0xffff) { // branch-flip
        if ((int)v10) { // branch-flip
          if (v39 <= v10) { // branch-flip
            if ((!v38) || (v39 != v10))
              __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v38,v39,0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
          }
          else {
            if (((char *)v38)[v10] <= '\xbf') {
              __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v38,v39,0);
            }
            v20 = v10;
          }
        }
        else {
          if (!v38) {
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v38,v39,0);
          }
          v8 = &dat_107811141;
          v20 = 1;
        }
      }
      else {
        if (v39 <= 1)
          v20 = 1;
        v8 = &dat_107811141;
        if (v39)
          v8 = v38;
      }
    }
    else {
      v8 = (void *)0x1;
      v20 = 0;
    }
    if ((v20 <= v13) && (!memcmp(v8,v12,v20))) {
      v1 = (long *)((long)v12 + v20);
      if (v13 - v20 != 0x12) { // branch-flip
        v34 = v11;
        v33 = v9;
        if (v13 - v20 != 10) goto label_100dfcc44;
        v14 = *v1 == 0x736e6f707365722f && *(short *)&v1[1] == 0x7365;
      }
      else {
        v14 = (*v1 == 0x736e6f707365722f && v1[1] == 0x61706d6f632f7365) && *(short *)&v1[2] == 0x7463;
      }
    }
    else {
      v14 = 0;
    }
label_100dfcd40:
    v8 = v38;
    v10 = v39;
    v34 = v11;
    v33 = v9;
    if (2 <= v16) {
label_100dfcd44:
      (**(void **)(*v25 + 0x20))(v25[3],v25[1],v25[2]);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,0x20,8);
      v38 = v8;
      v39 = v10;
      v34 = v11;
      v33 = v9;
    }
label_100dfcd68:
    (**(void **)(v28 + 0x20))(v26,v33,v34);
    (**(void **)(v29 + 0x20))(v27,v38,v39);
    if (!v14) goto label_100dfce3c;
    if (8 <= v13) {
label_100dfcda4:
      if (*(long *)((long)v12 + (v13 - 8)) == 0x746361706d6f632f)
        return 1;
    }
label_100dfcdc4:
    if (((long *)a0)[0x1c] != 1)
      return 0;
    if (v19 & 1) goto label_100dfcec8;
    v5 = ((unsigned long *)a0)[0x1e];
    v7[0] = ((long *)a0)[0x1f];
    v7[1] = 0;
    v7[2] = 0;
    __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtNtCs8hsSsqM5tuH_9delta_app27proxy_switching_http_client18CompactionMetadataEB19_(&v6,&v5);
    v11 = CONCAT71(v30,v6);
    if (v11 != -2) {
      v9 = __RNvMs0_NtCs8hsSsqM5tuH_9delta_app27proxy_switching_http_clientNtB5_18CompactionMetadata19requests_compaction(&v6);
      if (v11 > 0) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v11 << 3,8);
        return v9;
      }
      return v9;
    }
    v11 = *v31;
    v12 = v31;
    if (v11 != 1) goto label_100dfcefc;
    v13 = v31[1];
    if (((v13 & 3) - 2 <= 1) || (!(v13 & 3))) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,0x28,8); // return-dupe
      return 0;
    }
    v7[0] = v13 - 1; // return-dupe
    v5 = CONCAT71(SUB87(v5,1),3);
    __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(v7);
  }
  else {
    v13 = 0;
    v19 = 0;
    v12 = (long *)0x1;
label_100dfcb74:
    __RNvMNtCs4z3ic4TTpvl_5bytes5bytesNtB2_5Bytes15copy_from_slice(&v5,"https://api.openai.com/v1",0x19);
    __RNvMNtCsfEQ4U5E6tFz_4http3uriNtB2_3Uri11from_shared(&v6,&v5);
    v2 = v6;
    v17 = v6;
    v16 = v6;
    if (v6 != 0xff) {
      v25 = v31;
      v26 = CONCAT71(v36,v35);
      v27 = v40;
      v28 = v32;
      v10 = v41;
      v29 = v37;
      if (!((long *)a0)[0x10]) {
        v15 = v6;
        if (!v34) goto label_100dfcc8c;
        __RNvNtNtCsfEQ4U5E6tFz_4http3uri9authority4host(v33,v34);
label_100dfcc44:
        v14 = 0;
        v11 = v34;
        v9 = v33;
        goto label_100dfcd40;
      }
      v23 = __RNvNtNtCsfEQ4U5E6tFz_4http3uri9authority4host(((unsigned long *)a0)[0xf],((long *)a0)[0x10]);
      v8 = SUB168(v23,0);
      v11 = v34; // branch-flip
      v9 = v33;
      if (v34) {
        v24 = __RNvNtNtCsfEQ4U5E6tFz_4http3uri9authority4host(v33,v34);
        if (((v8) && (SUB168(v23,8) == SUB168(v24,8))) && (!memcmp(v8,SUB168(v24,0),SUB168(v23,8)))) {
label_100dfcc20:
          v16 = v17;
          goto label_100dfcc90;
        }
      }
      else if (!v8) goto label_100dfcc20;
      v14 = 0;
      v8 = v38;
      v10 = v39;
      if (2 <= v2) goto label_100dfcd44;
      goto label_100dfcd68;
    }
label_100dfce3c:
    if (((long *)a0)[0x10]) {
      v23 = __RNvNtNtCsfEQ4U5E6tFz_4http3uri9authority4host(((unsigned long *)a0)[0xf],((long *)a0)[0x10]);
      if ((v13 == 0x1c) && ((((*v12 == 0x646e656b6361622f && v12[1] == 0x646f632f6970612d) && v12[2] == 0x6f707365722f7865) && *(int *)&v12[3] == 0x7365736e) && SUB168(v23,8) == 0xb)) {
        v14 = *SUB168(v23,0) == 0x2e74706774616863;
        v4 = *(long *)((long)SUB168(v23,0) + 3) == 0x6d6f632e74706774;
        v2 = v19;
        if (v14 && v4)
          v2 = 1;
        if (!(v2 & 1))
          return 0;
        if (v14 && v4) goto label_100dfcda4;
        goto label_100dfcdc4;
      }
    }
    if (!(v19 & 1))
      return 0;
    if (((long *)a0)[0x1c] != 1)
      return 0;
label_100dfcec8:
    v5 = ((unsigned long *)a0)[0x1e];
    v7[0] = ((long *)a0)[0x1f];
    v7[1] = 0;
    v7[2] = 0;
    __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtNtCs8hsSsqM5tuH_9delta_app27proxy_switching_http_client24HostedCompactionMetadataEB19_(&v6,&v5);
    v11 = CONCAT71(v30,v6);
    if (v11 != -2) {
      if (v35 != '\x01') { // branch-flip
        v9 = 0;
        if (v11 < 1)
          return 0;
      }
      else if ((8 <= v13) && (*(long *)((long)v12 + (v13 - 8)) == 0x746361706d6f632f)) {
        v9 = 1;
        if (v11 <= 0)
          return 1;
      }
      else {
        v9 = __RNvMs0_NtCs8hsSsqM5tuH_9delta_app27proxy_switching_http_clientNtB5_18CompactionMetadata19requests_compaction(&v6);
        if (v11 <= 0)
          return v9;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v11 << 3,8);
      return v9;
    }
    v11 = *v31;
    v12 = v31;
    if (v11 == 1) {
      v13 = v31[1];
      if (((v13 & 3) - 2 <= 1) || (!(v13 & 3))) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,0x28,8);
        return 0;
      }
      v7[0] = v13 - 1;
      v5 = CONCAT71(SUB87(v5,1),3);
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(v7);
      v31 = v12;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,0x28,8);
      return 0;
    }
label_100dfcefc:
    v31 = v12;
    if ((v11) || (!v12[2])) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,0x28,8);
      return 0;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[1],v12[2],1);
  }
  v31 = v12;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,0x28,8);
  return 0;
}
