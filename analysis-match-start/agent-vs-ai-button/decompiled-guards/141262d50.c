// Entry: 141262d50
// Requested addresses: 141262d50
// Status: ok

void FUN_141262d50(undefined8 param_1,longlong param_2,undefined1 *param_3)

{
  undefined1 uVar1;
  
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  uVar1 = func_0x00014125f900();
  *param_3 = uVar1;
  return;
}


