// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::custom_provider_settings::CustomModelForm>::new
// Address: 0x100ab623c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCs8hsSsqM5tuH_9delta_app24custom_provider_settingsNtB5_15CustomModelForm3new(struct_150 *a0,void *a1,unsigned char a2,unsigned char a3,unsigned long a4) // return-dupe
{
  unsigned char v1; // stack - 0x104 | w1 | w2 | w21 | w28
  unsigned char v2; // w28
  char v3 [16]; // q1 | stack - 0xa0
  unsigned long v4; // d0 | stack - 0x100
  unsigned long v5; // d0 | stack - 0xe0
  unsigned long v6; // d0 | stack - 0xc0
  long v7; // stack - 0x80 | x1
  void *v8; // x0 | x25
  void *v9; // x0 | x26 | x27 | x28
  void *v10; // x0 | x28
  char v11; // w8
  unsigned long v12; // x0 | x1 | x20 | x24 | x8
  unsigned long v13; // x20
  long v14; // x1 | x26
  unsigned long v15; // stack - 0x78 | x26 | x27
  unsigned __int128 v16; // x1:x0
  unsigned long v17; // q0 | stack - 0xf8
  unsigned long v18; // d1 | stack - 0xf0
  unsigned long v19; // q1 | stack - 0xe8
  unsigned long v20; // q0 | stack - 0xd8
  unsigned long v21; // d1 | stack - 0xd0
  unsigned long v22; // q1 | stack - 0xc8
  unsigned long v23; // q0 | stack - 0xb8
  unsigned long v24; // d1 | stack - 0xb0
  unsigned long v25; // q1 | stack - 0xa8
  char v26 [16]; // q0 | stack - 0x90
  unsigned long v27; // stack - 0x78 | x26
  unsigned long v28; // stack - 0x70 | x3
  
  v13 = 100000;
  v16 = __RNvMsf_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impy4__fmt(100000,v3,0x14);
  v12 = SUB168(v16,8);
  if (0 <= (long)v12) { // branch-flip
    if (v12) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = 1;
      v8 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,1);
      if (v8) {
        memcpy(v8,SUB168(v16,0),v12);
        if (a1) goto label_100ab62d4;
        goto label_100ab6364;
      }
      goto label_100ab63e8;
    }
    v8 = (void *)0x1;
    if (!a1) {
label_100ab6364:
      __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(&v4,v8,v12,1,0,0,a4);
label_100ab6384:
      if (v12)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v12,1);
      if (a1)
        v13 = ((unsigned long *)a1)[6];
      v12 = v13 / 5;
      if (v12 <= 2000)
        v12 = 2000;
      if (v13 <= v12)
        v12 = v13;
      if (32000 <= v12)
        v12 = 32000;
      v16 = __RNvMsf_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impy4__fmt(v12,v3,0x14);
      v12 = SUB168(v16,8);
      v9 = SUB168(v16,0);
      if (0 <= (long)v12) goto label_100ab63f4;
      goto label_100ab63e4;
    }
label_100ab62d4:
    v16 = __RNvMsf_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impy4__fmt(((unsigned long *)a1)[6],v3,0x14);
    v14 = SUB168(v16,8);
    if (v14 < 0) goto label_100ab644c;
    if (!v14) goto label_100ab6364;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v14,1);
    v1 = a3;
    v2 = 1;
    if (v9) {
      memcpy(v9,SUB168(v16,0),v14);
      __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(&v4,v8,v12,v9,v14,0,a4);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v14,1);
      goto label_100ab6384;
    }
  }
  else {
label_100ab63e4:
    v15 = 0;
label_100ab63e8:
    do {
      v9 = (void *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v15,v12);
label_100ab63f4:
      if (!v12) {
        v8 = (void *)0x1;
        if (a1) goto label_100ab6434;
        goto label_100ab64c8;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = 1;
      v8 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,1);
    } while (!v8);
    memcpy(v8,v9,v12);
    if (!a1) {
label_100ab64c8:
      __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(&v5,v8,v12,1,0,0,a4);
      goto label_100ab64e8;
    }
label_100ab6434:
    v16 = __RNvMsf_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impy4__fmt(((unsigned long *)a1)[7],v3,0x14);
    v14 = SUB168(v16,8);
    v9 = SUB168(v16,0);
    if (0 <= v14) goto label_100ab645c;
label_100ab644c:
    v1 = a2;
    v2 = 0;
  }
  do {
    a3 = v2;
    a2 = v1;
    v9 = (void *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a3,v14);
label_100ab645c:
    if (!v14) goto label_100ab64c8;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v14,1);
    v1 = a2;
    v2 = 1;
  } while (!v10);
  memcpy(v10,v9,v14);
  __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(&v5,v8,v12,v10,v14,0,a4);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v14,1);
label_100ab64e8:
  if (v12)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v12,1);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v3,&v5);
  v16 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app27llm_providers_settings_page24LlmProvidersSettingsPageE7observeNtCs6PNnNduvsdy_10text_input9TextInputNCNvMs0_NtBX_24custom_provider_settingsNtB37_15CustomModelForm3news1_0EBX_(a4,&v4,v3);
  if (a1) { // branch-flip
    __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(&v6,0x1078044b2,0x11,((unsigned long *)a1)[1],((unsigned long *)a1)[2],0,a4);
    __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs8hsSsqM5tuH_9delta_app(&v7,((unsigned long *)a1)[4],((unsigned long *)a1)[5],0x107803d10,2);
    __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(v3,0x1078044c3,0x11,v27,v28,0,a4);
    a2 = ((unsigned char *)a1)[0x40];
    a3 = ((unsigned char *)a1)[0x41];
    v11 = ((char *)a1)[0x42];
    v15 = v27;
  }
  else {
    v15 = 1;
    __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(&v6,0x1078044b2,0x11,1,0,0,a4);
    __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings5input(v3,0x1078044c3,0x11,1,0,0,a4);
    v7 = 0;
    v11 = 1;
  }
  a0->field_0x60 = v6;
  a0->field_0x68 = v23;
  a0->field_0x70 = v24;
  a0->field_0x78 = v25;
  a0->field_0x80 = v4;
  a0->field_0x88 = v17;
  a0->field_0x90 = v18;
  a0->field_0x98 = v19;
  a0->field_0xa0 = v5;
  a0->field_0xa8 = v20;
  a0->field_0xb0 = v21;
  a0->field_0xb8 = v22;
  *(char (*)[16])a0->field_0xc0 = *(unsigned __int128 *)v3;
  *(char (*)[16])&a0->field_0xc0[0x10] = *(unsigned __int128 *)v26;
  a0->field_0xf0 = a2 & 1;
  a0->field_0xf1 = a3 & 1;
  a0->field_0xf2 = v11;
  a0->field_0x0 = 0xffffffffffffffff;
  a0->field_0xe0 = SUB168(v16,0);
  a0->field_0xe8 = SUB168(v16,8);
  if (v7) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v7,1);
    return;
  }
  return;
}
