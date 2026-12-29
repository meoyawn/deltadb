// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::open_router_error
// Address: 0x1025fadb0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8IpwkmZUuEM_11thread_view17open_router_error(unsigned long *a0,unsigned long *a1) // return-dupe x4
{
  long *v1; // x9
  char v2 [16]; // q0 | ram 0x109636598 | stack - 0x68 | stack - 0x70 | w8 | x19 | x20 | x22 | x8
  unsigned long v3; // stack - 0x68 | stack - 0x70 | tmp_ldxn | x19 | x8 | x9
  unsigned long *v4; // x1 | x21
  unsigned long v5; // x0 | x10 | x8
  long v6; // x9
  unsigned long v7; // x9
  unsigned long *v8; // stack - 0x60 | x20
  unsigned long *v9; // stack - 0x60 | x1 | x21
  unsigned long *v10; // x22
  unsigned long *v11; // stack - 0x60 | x1 | x19 | x23
  unsigned __int128 v12; // x1:x0
  unsigned long *v13; // ram 0x1096365a8 | stack - 0x60 | x20 | x21 | x23 | x8
  
  v5 = *a1;
  v3 = 0;
  if (0x19 <= v5)
    v3 = v5 - 0x19;
  if ((unsigned long)(v3 - 2U) <= 4) {
label_1025fade4:
    *a0 = 0xffffffffffffffff;
    return;
  }
  v11 = a1;
  if (v3) {
    v11 = (unsigned long *)a1[1];
    v5 = *v11;
  }
  if (0xf <= v5) goto label_1025fade4;
  memcpy(&v2,&dat_109636598,0x10);
  v13 = dat_1096365a8;
  v5 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&v11[10],v2);
  if (!(v5 & 1)) {
    if (0x19 <= v2[0]) {
      v3 = *(long *)*(unsigned long *)&v2[8];
      *(long *)*(unsigned long *)&v2[8] = v3 + -1;
      LORelease();
      if (v3 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch((unsigned long)v2 | 8);
      }
    }
label_1025fadec:
    *a0 = 0xffffffffffffffff;
    return;
  }
  if (0x19 <= v2[0]) {
    v3 = *(long *)*(unsigned long *)&v2[8];
    *(long *)*(unsigned long *)&v2[8] = v3 + -1;
    LORelease();
    if (v3 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch((unsigned long)v2 | 8);
    }
  }
  __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError26provider_rejection_message(v2,a1);
  if (*(unsigned long *)v2 == -2) goto label_1025fadec;
  v9 = v13;
  v10 = (unsigned long *)*(unsigned long *)&v2[8];
  if (*(unsigned long *)v2 != -1) { // branch-flip
    v3 = *(unsigned long *)v2;
    v8 = (unsigned long *)*(unsigned long *)&v2[8];
  }
  else {
    __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8IpwkmZUuEM_11thread_view(v2,v13,0,1,1);
    v3 = *(unsigned long *)&v2[8];
    if (*(unsigned long *)v2 == 1) {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(*(unsigned long *)&v2[8],v13);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,v13); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v8 = v13;
    if (v9)
      memcpy(v13,v10,(unsigned long)v9);
  }
  v6 = *v11 - (unsigned long)(*v11 != 0);
  if (v6 != 5) { // branch-flip
    if (v6 == 6) {
      v12 = __RNvCs8IpwkmZUuEM_11thread_view28open_router_key_settings_url(v8,v9);
      v4 = SUB168(v12,8);
      if (SUB168(v12,0)) { // branch-flip
        __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8IpwkmZUuEM_11thread_view(v2,v4,0,1,1);
        v10 = (unsigned long *)*(unsigned long *)&v2[8];
        if (*(unsigned int *)v2 & 1)
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,v13);
        v11 = v13;
        v9 = v4;
        if (v4)
          memcpy(v13,SUB168(v12,0),(unsigned long)v4);
      }
      else {
        v10 = (unsigned long *)0xffffffffffffffff;
      }
      *a0 = 0;
      a0[1] = (unsigned long)v10;
      a0[2] = (unsigned long)v11;
      a0[3] = (unsigned long)v9;
      goto label_1025fb168;
    }
  }
  else if (v11[5] != 0xffffffffffffffff) {
    v1 = (long *)v11[6];
    v5 = v11[7];
    if (v5 != 0xf) { // branch-flip
      if (v5 != 9) { // branch-flip
        if ((v5 != 3) || (*(short *)v1 != 0x3034 || ((char *)v1)[2] != '4')) goto label_1025fb160;
label_1025fb024:
        if ((unsigned long *)0x13 <= v9) {
          if ((*v8 == 0x6f70646e65206f4e && v8[1] == 0x756f662073746e69) && *(long *)((long)v8 + 0xb) == 0x20646e756f662073) {
label_1025fb180:
            a0[2] = (unsigned long)v8;
            a0[3] = (unsigned long)v9;
            v7 = 1;
            goto label_1025fadec;
          }
          if ((unsigned long *)0x23 <= v9) {
            if ((((*v8 == 0x776f6c6c61206f4e && v8[1] == 0x69766f7270206465) && v8[2] == 0x6572612073726564) && v8[3] == 0x62616c6961766120) && *(long *)((long)v8 + 0x1b) == 0x20656c62616c6961) goto label_1025fb180;
          }
        }
        if (v5 != 9) goto label_1025fb160;
      }
      else if (*v1 == 0x6e756f665f746f6e && *(char *)&v1[1] == 'd') goto label_1025fb024;
      if (*v1 != 0x6e756f665f746f6e || *(char *)&v1[1] != 'd') goto label_1025fb160;
    }
    else if (*v1 != 0x6f6e5f6567616d69 || *(long *)((long)v1 + 7) != 0x646e756f665f746f) goto label_1025fb160;
    a0[2] = (unsigned long)v8;
    a0[3] = (unsigned long)v9;
    v7 = 2;
label_1025fadec:
    *a0 = v7;
    a0[1] = v3;
    return;
  }
label_1025fb160:
  *a0 = 0xffffffffffffffff;
label_1025fb168:
  if (!v3)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v3,1);
  return;
}
