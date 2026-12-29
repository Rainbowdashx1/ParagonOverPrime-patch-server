// Entry: 1438218d0
// Status: ok

void FUN_1438218d0(longlong param_1)

{
  longlong *plVar1;
  longlong lVar2;
  longlong lStack_18;
  undefined8 uStack_10;
  
  lVar2 = *(longlong *)(param_1 + 600);
  if (lVar2 != 0) {
    if (*(longlong *)(lVar2 + 0x250) != 0) {
      return;
    }
    FUN_143593870(lVar2,param_1);
    plVar1 = *(longlong **)(param_1 + 600);
    if (plVar1 != (longlong *)0x0) {
      lVar2 = FUN_143ba6280();
      if ((((*(int *)(lVar2 + 0x38) <= *(int *)(plVar1[2] + 0x38)) &&
           (*(longlong *)(*(longlong *)(plVar1[2] + 0x30) + (longlong)*(int *)(lVar2 + 0x38) * 8) ==
            lVar2 + 0x30)) && ((char)plVar1[0x59] != '\0')) &&
         (*(longlong *)(plVar1[0x57] + 0xe90) == *(longlong *)(param_1 + 600))) {
        (**(code **)(*plVar1 + 0xd40))(plVar1,param_1);
      }
    }
  }
  lVar2 = FUN_143398730(param_1);
  if (lVar2 != 0) {
    uStack_10 = *(undefined8 *)(param_1 + 600);
    lStack_18 = param_1;
    FUN_140be68a0(lVar2 + 0x78,&lStack_18);
  }
  return;
}


