// Entry: 1414e04a0
// Requested addresses: 1414e04a0
// Status: ok

undefined8 FUN_1414e04a0(longlong *param_1)

{
  char cVar1;
  longlong lVar2;
  longlong lVar3;
  
  lVar2 = (**(code **)(*param_1 + 0x160))();
  lVar2 = *(longlong *)(lVar2 + 0x180);
  if (lVar2 != 0) {
    lVar3 = FUN_141b559b0();
    if ((*(int *)(lVar3 + 0x38) <= *(int *)(*(longlong *)(lVar2 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar2 + 0x10) + 0x30) + (longlong)*(int *)(lVar3 + 0x38) * 8)
        == lVar3 + 0x30)) goto LAB_1414e04e0;
  }
  lVar2 = 0;
LAB_1414e04e0:
  cVar1 = FUN_141f72220(lVar2);
  if (cVar1 == '\0') {
    return 0;
  }
  return *(undefined8 *)(lVar2 + 0x248);
}


