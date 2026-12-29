// Function: FUN_141884690
// Entry: 141884690
// Status: ok

void FUN_141884690(longlong param_1)

{
  int iVar1;
  longlong *plVar2;
  uint uVar3;
  longlong lVar4;
  uint uVar5;
  longlong lVar6;
  
  func_0x0001431675d0();
  plVar2 = *(longlong **)(param_1 + 0x268);
  lVar6 = 0;
  if (plVar2 != (longlong *)0x0) {
    iVar1 = *(int *)((longlong)plVar2 + 0xc);
    if (iVar1 < iRam00000001461958d4) {
      uVar5 = iVar1 >> 0x1f & 0xffff;
      uVar3 = iVar1 + uVar5;
      lVar4 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar3 >> 0x10) * 8) +
              (longlong)(int)((uVar3 & 0xffff) - uVar5) * 0x18;
    }
    else {
      lVar4 = 0;
    }
    if ((*(uint *)(lVar4 + 8) >> 0x1d & 1) == 0) {
      (**(code **)(*plVar2 + 0x280))(plVar2,2);
    }
  }
  plVar2 = *(longlong **)(param_1 + 0x270);
  if (plVar2 == (longlong *)0x0) {
    *(undefined1 *)(param_1 + 700) = 0;
    return;
  }
  iVar1 = *(int *)((longlong)plVar2 + 0xc);
  if (iVar1 < iRam00000001461958d4) {
    uVar5 = iVar1 >> 0x1f & 0xffff;
    uVar3 = iVar1 + uVar5;
    lVar6 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar3 >> 0x10) * 8) +
            (longlong)(int)((uVar3 & 0xffff) - uVar5) * 0x18;
  }
  if ((*(uint *)(lVar6 + 8) >> 0x1d & 1) == 0) {
    (**(code **)(*plVar2 + 0x280))(plVar2,2);
  }
  *(undefined1 *)(param_1 + 700) = 0;
  return;
}


