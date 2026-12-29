// Entry: 141555800
// Requested addresses: 141555800
// Status: ok

void FUN_141555800(longlong param_1)

{
  longlong *plVar1;
  undefined8 uVar2;
  undefined8 uVar3;
  longlong lVar4;
  longlong alStack_18 [2];
  
  if ((*(char *)(param_1 + 0x241) != '\0') && (1 < *(int *)(param_1 + 0x250))) {
    plVar1 = (longlong *)(param_1 + 0x248);
    uVar2 = FUN_140805450(alStack_18,plVar1);
    uVar3 = FUN_1414e04a0(param_1);
    FUN_141500b00(uVar3,uVar2);
    lVar4 = FUN_1414e04a0(param_1);
    FUN_140be68a0(lVar4 + 0x38,0);
    uVar2 = FUN_140805450(alStack_18,plVar1);
    FUN_1415558e0(param_1,uVar2);
    *(undefined1 *)(param_1 + 0x241) = 0;
    alStack_18[0] = 0;
    alStack_18[1] = 0;
    if (plVar1 != alStack_18) {
      if (*plVar1 != 0) {
        FUN_141ca4720();
      }
      *plVar1 = 0;
      *(undefined8 *)(param_1 + 0x250) = 0;
    }
  }
  return;
}


