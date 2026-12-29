// Function: FUN_141bbdea0
// Entry: 141bbdea0
// Status: ok

void FUN_141bbdea0(longlong *param_1,undefined1 *param_2)

{
  longlong **pplVar1;
  longlong lVar2;
  undefined8 uVar3;
  longlong *plVar4;
  longlong *plVar5;
  uint uVar6;
  int iVar7;
  undefined1 uStack_58;
  undefined1 uStack_57;
  longlong *plStack_50;
  ulonglong uStack_48;
  
  plStack_50 = (longlong *)0x0;
  uStack_48 = 0;
  uStack_58 = *param_2;
  uStack_57 = param_2[1];
  pplVar1 = (longlong **)(param_2 + 8);
  if (&plStack_50 != pplVar1) {
    uVar6 = *(uint *)(param_2 + 0x10);
    plVar5 = *pplVar1;
    uStack_48 = (ulonglong)uVar6;
    if (uVar6 == 0) {
      uStack_48 = 0;
    }
    else {
      FUN_140863390(&plStack_50,uVar6,0);
      plVar5 = plVar5 + 2;
      plVar4 = plStack_50;
      do {
        *plVar4 = 0;
        iVar7 = (int)plVar5[-1];
        lVar2 = plVar5[-2];
        *(int *)(plVar4 + 1) = iVar7;
        if (iVar7 == 0) {
          *(undefined4 *)((longlong)plVar4 + 0xc) = 0;
        }
        else {
          FUN_1408132f0(plVar4,iVar7,0);
          func_0x0001443f7454(*plVar4,lVar2);
        }
        plVar4[2] = *plVar5;
        plVar4 = plVar4 + 3;
        plVar5 = plVar5 + 3;
        uVar6 = uVar6 - 1;
      } while (uVar6 != 0);
    }
  }
  lVar2 = *param_1;
  uVar3 = FUN_141f6db20(param_1,uRam00000001460b67c0);
  (**(code **)(lVar2 + 0x220))(param_1,uVar3,&uStack_58);
  plVar5 = plStack_50;
  for (iVar7 = (int)uStack_48; iVar7 != 0; iVar7 = iVar7 + -1) {
    if (*plVar5 != 0) {
      FUN_141ca4720();
    }
    plVar5 = plVar5 + 3;
  }
  if (plStack_50 != (longlong *)0x0) {
    FUN_141ca4720(plStack_50);
  }
  iVar7 = *(int *)(param_2 + 0x10);
  plVar5 = *pplVar1;
  if (iVar7 != 0) {
    do {
      if (*plVar5 != 0) {
        FUN_141ca4720();
      }
      plVar5 = plVar5 + 3;
      iVar7 = iVar7 + -1;
    } while (iVar7 != 0);
    plVar5 = *pplVar1;
  }
  if (plVar5 != (longlong *)0x0) {
    FUN_141ca4720(plVar5);
  }
  return;
}


