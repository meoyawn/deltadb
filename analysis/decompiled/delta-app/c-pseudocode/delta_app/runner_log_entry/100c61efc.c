// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::runner_log_entry
// Address: 0x100c61efc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8hsSsqM5tuH_9delta_app16runner_log_entry(char (*a0)[16],struct_36 *a1)
{
  char v1 [16]; // q1 | ram 0x107809517 | ram 0x107809526
  char v2 [16]; // q0 | ram 0x107809526 | ram 0x107809527
  char v3 [16]; // q0 | q1 | stack - 0xe0 | x1 | x8
  int v4; // stack - 0x5c | w0
  char *v5; // sp | stack - 0x70
  char v6 [16]; // q0 | stack - 0x88 | stack - 0x90 | x0 | x20 | x21
  int v7; // w0 | w8
  undefined8 v8; // stack - 0x90 | x0 | x20 | x21
  undefined8 v9; // x1
  long v10; // x21 | x22 | x24
  long v11; // x20 | x21 | x8
  unsigned long v12; // x22
  long v13; // x21 | x24 | x25
  char v14 [16]; // q0 | q1 | stack - 0xd0 | x0 | x2
  unsigned long v15; // d0 | stack - 0xc0
  unsigned long v16; // q0 | stack - 0xb8
  unsigned long v17; // d1 | stack - 0xb0
  unsigned long v18; // q1 | stack - 0xa8
  unsigned long v19; // stack - 0xa0 | x8
  unsigned long v20; // stack - 0x80 | x8
  void *v21; // stack - 0x68
  int v22; // stack - 0x58 | w9
  int v23; // stack - 0x54 | w8
  
  v7 = a1->field_0x0;
  if (3 <= v7) { // branch-flip
    if (5 <= v7) { // branch-flip
      if (v7 != 5) { // branch-flip
        *(unsigned __int128 *)v3 = *(char (*)[16])a1->field_0x8;
        *(unsigned __int128 *)v14 = *(char (*)[16])&a1->field_0x8[0x10];
        v21 = __RNvXs_NtNtCs4z3ic4TTpvl_5bytes3fmt5debugNtNtB8_5bytes5BytesNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        v5 = v3;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x109362a71,&v5);
        __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&v4);
        (**(void **)(*(unsigned long *)v3 + 0x20))(*(unsigned long *)&v14[8],*(unsigned long *)&v3[8],*(unsigned long *)v14);
        v8 = 0x107809536;
        v12 = 2;
        v9 = 0xb;
      }
      else {
        *(unsigned __int128 *)v6 = *(char (*)[16])a1->field_0x8;
        v20 = *(unsigned long *)&a1->field_0x8[0x10];
        __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&v4);
        v8 = 0x107809536;
        v12 = 1;
        v9 = 0xb;
      }
    }
    else if (v7 != 3) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      *(unsigned long **)&v6[8] = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2f,1);
      if (!*(unsigned long **)&v6[8])
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2f); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v1[0xf] = dat_107809526;
      memcpy(&v1,&dat_107809517,0xf);
      **(unsigned long **)&v6[8] = dat_107809507;
      (*(unsigned long **)&v6[8])[1] = dat_10780950f;
      *(char (*)[16])&(*(unsigned long **)&v6[8])[2] = *(unsigned __int128 *)v1;
      memcpy(&v2[1],&dat_107809527,0xf);
      v2[0] = dat_107809526;
      *(char (*)[16])((long)*(unsigned long **)&v6[8] + 0x1f) = *(unsigned __int128 *)v2;
      *(unsigned long *)v6 = 0x2f;
      v20 = 0x2f;
      __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&v4);
      v8 = 0x107809501;
      v12 = 2;
      v9 = 6;
    }
    else {
      *(unsigned __int128 *)v6 = *(char (*)[16])&a1->field_0x8[8];
      v20 = a1->field_0x20;
      v10 = *(long *)a1->field_0x8 % 1000;
      v11 = (v10 >> 0x3f) + *(long *)a1->field_0x8 / 1000;
      v13 = v11 % 0x15180;
      v11 = (v13 >> 0x3f) + v11 / 0x15180;
      if ((0xffffffff00000000 <= (unsigned long)(v11 - 0x7ff506c5U)) && (v7 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate25from_num_days_from_ce_opt((int)v11 + 0xaf93b), v7)) {
        v23 = (((unsigned int)(v10 >> 0x3f) & 1000) + (int)v10) * 1000000;
        v22 = ((unsigned int)(v13 >> 0x3f) & 0x15180) + (int)v13;
        v4 = v7;
      }
      else {
        __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&v4);
      }
      v8 = 0x107809501;
      v12 = 1;
      v9 = 6;
    }
  }
  else {
    if (v7) { // branch-flip
      if (v7 != 1) {
        v5 = (char *)CONCAT44(((unsigned int *)&v5)[1],a1->field_0x4);
        v11 = *(long *)a1->field_0x8;
        v12 = 3;
        if (a1->field_0x4)
          v12 = 1;
        *(unsigned long *)&v3[8] = (unsigned long)__RNvXs9_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3implNtB9_7Display3fmt;
        *(unsigned long *)v3 = (unsigned long)&v5;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x109362a56,v3);
        v10 = v11 % 1000;
        v11 = (v10 >> 0x3f) + v11 / 1000;
        v13 = v11 % 0x15180;
        v11 = (v13 >> 0x3f) + v11 / 0x15180;
        if ((0xffffffff00000000 <= (unsigned long)(v11 - 0x7ff506c5U)) && (v7 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate25from_num_days_from_ce_opt((int)v11 + 0xaf93b), v7)) {
          v23 = (((unsigned int)(v10 >> 0x3f) & 1000) + (int)v10) * 1000000;
          v22 = ((unsigned int)(v13 >> 0x3f) & 0x15180) + (int)v13;
          v4 = v7;
        }
        else {
          __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&v4);
        }
        v8 = 0x107809501;
        v9 = 6;
        goto label_100c62438;
      }
      v11 = *(long *)*(char (*)[16])&a1->field_0x8[8];
      v8 = *(unsigned long *)&a1->field_0x8[0x10];
      v10 = *(long *)a1->field_0x8;
      __RNvCs8hsSsqM5tuH_9delta_app26formatted_runner_log_entry(v3,v8,a1->field_0x20);
      if (*(unsigned long *)v3) goto label_100c6213c;
      *(unsigned __int128 *)v6 = *(char (*)[16])&a1->field_0x8[8];
      v20 = a1->field_0x20;
      v13 = v10 % 1000;
      v11 = (v13 >> 0x3f) + v10 / 1000;
      v10 = v11 % 0x15180;
      v11 = (v10 >> 0x3f) + v11 / 0x15180;
      if ((0xffffffff00000000 <= (unsigned long)(v11 - 0x7ff506c5U)) && (v7 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate25from_num_days_from_ce_opt((int)v11 + 0xaf93b), v7)) {
        v23 = (((unsigned int)(v13 >> 0x3f) & 1000) + (int)v13) * 1000000;
        v22 = ((unsigned int)(v10 >> 0x3f) & 0x15180) + (int)v10;
        v4 = v7;
      }
      else {
        __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&v4);
      }
      v8 = 0x1078094f3;
      v12 = 2;
    }
    else {
      v11 = *(long *)*(char (*)[16])&a1->field_0x8[8];
      v8 = *(unsigned long *)&a1->field_0x8[0x10];
      v10 = *(long *)a1->field_0x8;
      __RNvCs8hsSsqM5tuH_9delta_app26formatted_runner_log_entry(v3,v8,a1->field_0x20);
      if (*(unsigned long *)v3) {
label_100c6213c:
        *(unsigned long *)a0[2] = v15;
        *(unsigned long *)&a0[2][8] = v16;
        *(unsigned long *)a0[3] = v17;
        *(unsigned long *)&a0[3][8] = v18;
        *(unsigned long *)a0[4] = v19;
        *a0 = *(unsigned __int128 *)v3;
        a0[1] = *(unsigned __int128 *)v14;
        if (!v11)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v11,1); // tail-call
        return;
      }
      *(unsigned __int128 *)v6 = *(char (*)[16])&a1->field_0x8[8];
      v20 = a1->field_0x20;
      v13 = v10 % 1000;
      v11 = (v13 >> 0x3f) + v10 / 1000;
      v10 = v11 % 0x15180;
      v11 = (v10 >> 0x3f) + v11 / 0x15180;
      if ((0xffffffff00000000 <= (unsigned long)(v11 - 0x7ff506c5U)) && (v7 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate25from_num_days_from_ce_opt((int)v11 + 0xaf93b), v7)) {
        v23 = (((unsigned int)(v13 >> 0x3f) & 1000) + (int)v13) * 1000000;
        v22 = ((unsigned int)(v10 >> 0x3f) & 0x15180) + (int)v10;
        v4 = v7;
      }
      else {
        __RNvMNtNtCs77YXHQgQ0SS_6chrono6offset3utcNtB2_3Utc3now(&v4);
      }
      v8 = 0x1078094e5;
      v12 = 3;
    }
    v9 = 0xe;
  }
label_100c62438:
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new((long)*a0 + 8,v8,v9);
  v8 = *(unsigned long *)v6;
  v9 = (unsigned long)*(unsigned long *)&v6[8];
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&a0[2],*(unsigned long *)&v6[8],v20);
  if (v8)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v8,1);
  *(unsigned long *)*a0 = v12;
  *(unsigned long *)&a0[3][8] = CONCAT44(v22,v4);
  *(int *)a0[4] = v23;
  return;
}
