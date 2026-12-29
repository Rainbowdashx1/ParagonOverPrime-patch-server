// Function: FUN_14153bcd0
// Entry: 14153bcd0
// Status: ok

undefined8 FUN_14153bcd0(longlong *param_1)

{
  longlong lVar1;
  longlong lVar2;
  
  lVar1 = (**(code **)(*param_1 + 0x160))();
  lVar1 = *(longlong *)(lVar1 + 0x180);
  if (lVar1 != 0) {
    lVar2 = FUN_141b559b0();
    if ((*(int *)(lVar2 + 0x38) <= *(int *)(*(longlong *)(lVar1 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar1 + 0x10) + 0x30) + (longlong)*(int *)(lVar2 + 0x38) * 8)
        == lVar2 + 0x30)) {
      return *(undefined8 *)(lVar1 + 0x2f0);
    }
  }
  return 0;
}


