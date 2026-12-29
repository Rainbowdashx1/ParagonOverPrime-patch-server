// Entry: 141f85240
// Requested addresses: 141f85240
// Status: ok

void FUN_141f85240(undefined8 param_1,longlong param_2)

{
  int iVar1;
  undefined4 uVar2;
  longlong lVar3;
  
  iVar1 = *(int *)(param_2 + 0x68);
  uVar2 = **(undefined4 **)(param_2 + 0x20);
  *(undefined4 **)(param_2 + 0x20) = *(undefined4 **)(param_2 + 0x20) + 1;
  *(int *)(param_2 + 0x68) = iVar1 + 1;
  if (*(int *)(param_2 + 0x6c) < iVar1 + 1) {
    FUN_141f797c0(param_2 + 0x40,iVar1);
  }
  lVar3 = param_2 + 0x40;
  if (*(longlong *)(param_2 + 0x60) != 0) {
    lVar3 = *(longlong *)(param_2 + 0x60);
  }
  *(undefined4 *)(lVar3 + (longlong)iVar1 * 4) = uVar2;
  return;
}


