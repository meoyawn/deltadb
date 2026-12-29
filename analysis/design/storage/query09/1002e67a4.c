// Generated c pseudocode; not original source.
// Address: 0x1002e67a4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBZ_13cow_btree_map16CowBTreeMapEntryNtBX_11BTreeNodeIdB2r_ENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E10new_clonedCs8hsSsqM5tuH_9delta_app(unsigned long a0)
{
  long v1; // x0 | x21
  long v2; // x20
  
  v2 = *(long *)(*dat_1099fcd10)();
  if (v2) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x520,8);
    if (v1) {
      __RNvXs8_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_9BTreeNodeINtNtB7_13cow_btree_map16CowBTreeMapEntryNtB5_11BTreeNodeIdB1F_ENtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v1,a0);
      __RINvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB6_25StorageTransactionContext11alloc_boxedINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtB1q_13cow_btree_map16CowBTreeMapEntryNtB1o_11BTreeNodeIdB2T_ENtB6_16StorageAllocatorEECs8hsSsqM5tuH_9delta_app(v2,v1); // tail-call
      return;
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactionstream did not contain valid UTF-8delta_app::DeltaWindowinspector::InspectorDelegateHandledelta_app::invite_members_modal::InviteMembersModalinspector::history_model::HistoryModel",0x1c,0x109505840);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x520); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
