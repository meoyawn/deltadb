// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::thread_switcher::ThreadSwitcher>::new
// Address: 0x1010b0ec4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app15thread_switcherNtB2_14ThreadSwitcher3new(struct_41 *a0,unsigned long *a1,unsigned long a2,long a3,unsigned long *a4)
{
  unsigned long v1; // x10 | x9
  unsigned long v2; // x10 | x23 | x9
  unsigned long v3; // d0 | stack - 0x90
  unsigned long v4; // stack - 0x58 | x0 | x21
  unsigned long v5; // x0 | x21
  unsigned long v6; // x8
  unsigned long *v7; // x8
  unsigned char v8; // w24
  unsigned int v9; // w25
  unsigned long v10; // q0
  unsigned __int128 v11; // x1:x0
  unsigned long v12; // d0 | q0 | stack - 0x88
  unsigned long v13; // d1 | q0 | stack - 0x80
  char v14 [16]; // q1 | stack - 0x78
  char v15 [16]; // q0 | stack - 0x68
  
  v8 = *(unsigned char *)(a3 + 0x228f);
  if ((((v8 != *(unsigned char *)(a3 + 0x2290)) || (v8 & 1)) || (*(unsigned char *)(a3 + 0x2291) != *(unsigned char *)(a3 + 0x2292))) || ((*(unsigned char *)(a3 + 0x2291) & 1 || (*(char *)(a3 + 0x2293) == '\x01'))))
    v9 = *(unsigned int *)(a3 + 0x2290);
  else {
    v8 = 2;
  }
  v6 = a1[2];
  v1 = v6 - 1;
  if (!(a2 & 1))
    v1 = v6 - 1 != 0;
  v2 = 0;
  if (v6)
    v2 = v1;
  if (v2 < v6) {
    v7 = (unsigned long *)(a1[1] + v2 * 0x60);
    v12 = *v7;
    v13 = v7[1];
    *(unsigned __int128 *)v14 = *(char (*)[16])&v7[2];
    *(unsigned __int128 *)v15 = *(char (*)[16])&v7[4];
    v3 = 0;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app15thread_switcher14ThreadSwitcherE4emitNtBV_19ThreadSwitcherEventEBX_(a4,&v3);
  }
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&v3,*a4,0x10957c418);
  v11 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app15thread_switcher14ThreadSwitcherE12on_focus_outNCNvMBV_BT_3new0EBX_(a4,&v3,a3);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v11,0),SUB168(v11,8));
  v5 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
  v4 = v5;
  __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle14scroll_to_item(&v4,v2);
  a0->field_0x18 = v3;
  a0->field_0x20 = v12;
  a0->field_0x28 = v13;
  a0->field_0x30 = *(unsigned long *)v14;
  v10 = a1[1];
  a0->field_0x0 = *a1;
  a0->field_0x8 = v10;
  a0->field_0x10 = a1[2];
  a0->field_0x48 = v8;
  *(unsigned int *)a0->field_0x49 = v9;
  a0->field_0x38 = v5;
  a0->field_0x40 = v2;
  return;
}
