// Function: FUN_1418f1df0
// Entry: 1418f1df0
// Status: ok

void FUN_1418f1df0(longlong *param_1)

{
  longlong *plVar1;
  code *pcVar2;
  int iVar3;
  char cVar4;
  uint uVar5;
  undefined8 uVar6;
  longlong lVar7;
  longlong lVar8;
  longlong lVar9;
  uint uVar10;
  code *pcVar11;
  undefined8 uStackX_8;
  code *pcStack_28;
  int iStack_20;
  
  FUN_143166d10();
  uVar6 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar7 = func_0x000143a637b0(uVar6,0);
  if (lVar7 != 0) {
    lVar8 = FUN_141b6f910();
    if (((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar7 + 0x10) + 0x38)) &&
        (*(longlong *)
          (*(longlong *)(*(longlong *)(lVar7 + 0x10) + 0x30) + (longlong)*(int *)(lVar8 + 0x38) * 8)
         == lVar8 + 0x30)) && (cVar4 = func_0x0001415c8f40(lVar7), cVar4 == '\0')) {
      return;
    }
  }
  if (param_1[0x52] != 0) {
    iVar3 = *(int *)(param_1[0x52] + 0xc);
    if (iVar3 < iRam00000001461958d4) {
      uVar10 = iVar3 >> 0x1f & 0xffff;
      uVar5 = iVar3 + uVar10;
      lVar7 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
              (longlong)(int)((uVar5 & 0xffff) - uVar10) * 0x18;
    }
    else {
      lVar7 = 0;
    }
    if (((*(uint *)(lVar7 + 8) >> 0x1d & 1) == 0) && (param_1[0x53] != 0)) {
      iVar3 = *(int *)(param_1[0x53] + 0xc);
      if (iVar3 < iRam00000001461958d4) {
        uVar10 = iVar3 >> 0x1f & 0xffff;
        uVar5 = iVar3 + uVar10;
        lVar7 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                (longlong)(int)((uVar5 & 0xffff) - uVar10) * 0x18;
      }
      else {
        lVar7 = 0;
      }
      if ((*(uint *)(lVar7 + 8) >> 0x1d & 1) == 0) {
        pcStack_28 = FUN_1418fd960;
        iStack_20 = 0;
        lVar8 = func_0x0001443f746c(&UNK_144bd9840,&UNK_14457b294);
        lVar7 = 0;
        while (lVar9 = lVar8, lVar9 != 0) {
          lVar8 = func_0x0001443f746c(lVar9 + 2,&UNK_14457b294);
          lVar7 = lVar9;
        }
        FUN_141d7e0a0(&uStackX_8,lVar7 + 4,1);
        FUN_14156f560(param_1[0x52] + 0x2e8,param_1,&pcStack_28,uStackX_8);
        pcStack_28 = FUN_1418fd960;
        iStack_20 = 0;
        lVar8 = func_0x0001443f746c(&UNK_144bd9840,&UNK_14457b294);
        lVar7 = 0;
        while (lVar9 = lVar8, lVar9 != 0) {
          lVar8 = func_0x0001443f746c(lVar9 + 2,&UNK_14457b294);
          lVar7 = lVar9;
        }
        FUN_141d7e0a0(&uStackX_8,lVar7 + 4,1);
        FUN_14156f560(param_1[0x53] + 0x2e8,param_1,&pcStack_28,uStackX_8);
        lVar7 = FUN_14361e4a0(param_1,0);
        if ((lVar7 != 0) && (lVar7 = *(longlong *)(lVar7 + 0x228), lVar7 != 0)) {
          lVar8 = FUN_141aef960();
          if ((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar7 + 0x10) + 0x38)) &&
             (*(longlong *)
               (*(longlong *)(*(longlong *)(lVar7 + 0x10) + 0x30) +
               (longlong)*(int *)(lVar8 + 0x38) * 8) == lVar8 + 0x30)) {
            iVar3 = *(int *)(lVar7 + 0xc);
            if (iVar3 < iRam00000001461958d4) {
              uVar10 = iVar3 >> 0x1f & 0xffff;
              uVar5 = iVar3 + uVar10;
              lVar8 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                      (longlong)(int)((uVar5 & 0xffff) - uVar10) * 0x18;
            }
            else {
              lVar8 = 0;
            }
            if ((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) {
              FUN_140804c60(param_1[0x52] + 0x2d0,lVar7 + 0x328);
              FUN_140804c60(param_1[0x53] + 0x2d0,lVar7 + 0x328);
            }
          }
        }
        *(undefined1 *)(param_1[0x52] + 0x2a2) = 0;
        *(undefined1 *)(param_1[0x53] + 0x2a2) = 1;
        *(undefined1 *)(param_1[0x52] + 0x2a0) = 8;
        *(undefined1 *)(param_1[0x53] + 0x2a0) = 8;
      }
    }
  }
  lVar7 = param_1[0x51];
  if (lVar7 != 0) {
    iVar3 = *(int *)(lVar7 + 0xc);
    if (iVar3 < iRam00000001461958d4) {
      uVar10 = iVar3 >> 0x1f & 0xffff;
      uVar5 = iVar3 + uVar10;
      lVar8 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
              (longlong)(int)((uVar5 & 0xffff) - uVar10) * 0x18;
    }
    else {
      lVar8 = 0;
    }
    if (((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) && (*(longlong *)(lVar7 + 0x280) != 0)) {
      iVar3 = *(int *)(*(longlong *)(lVar7 + 0x280) + 0xc);
      if (iVar3 < iRam00000001461958d4) {
        uVar10 = iVar3 >> 0x1f & 0xffff;
        uVar5 = iVar3 + uVar10;
        lVar8 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                (longlong)(int)((uVar5 & 0xffff) - uVar10) * 0x18;
      }
      else {
        lVar8 = 0;
      }
      if ((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) {
        FUN_141877a80(lVar7);
        lVar7 = FUN_1418ed0e0(param_1);
        if (lVar7 != 0) {
          plVar1 = (longlong *)(lVar7 + 0x590);
          *(undefined4 *)(lVar7 + 0x598) = 0;
          if (*(int *)(lVar7 + 0x59c) != 0) {
            FUN_140864850(plVar1,0);
          }
          FUN_143156f60(*(undefined8 *)(param_1[0x51] + 0x280),&pcStack_28);
          pcVar2 = pcStack_28 + (longlong)iStack_20 * 8;
          for (pcVar11 = pcStack_28; pcVar11 != pcVar2; pcVar11 = pcVar11 + 8) {
            lVar8 = *(longlong *)pcVar11;
            iVar3 = *(int *)(lVar7 + 0x598);
            *(int *)(lVar7 + 0x598) = iVar3 + 1;
            if (*(int *)(lVar7 + 0x59c) < iVar3 + 1) {
              FUN_1408133f0(plVar1,iVar3);
            }
            *(longlong *)(*plVar1 + (longlong)iVar3 * 8) = lVar8;
            if (lVar8 != 0) {
              lVar9 = FUN_1431bd890();
              if ((*(int *)(lVar9 + 0x38) <= *(int *)(*(longlong *)(lVar8 + 0x10) + 0x38)) &&
                 (*(longlong *)
                   (*(longlong *)(*(longlong *)(lVar8 + 0x10) + 0x30) +
                   (longlong)*(int *)(lVar9 + 0x38) * 8) == lVar9 + 0x30)) {
                iVar3 = *(int *)(lVar8 + 0xc);
                if (iVar3 < iRam00000001461958d4) {
                  uVar10 = iVar3 >> 0x1f & 0xffff;
                  uVar5 = iVar3 + uVar10;
                  lVar9 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                          (longlong)(int)((uVar5 & 0xffff) - uVar10) * 0x18;
                }
                else {
                  lVar9 = 0;
                }
                if (((*(uint *)(lVar9 + 8) >> 0x1d & 1) == 0) &&
                   (lVar8 = func_0x0001431580b0(lVar8), lVar8 != 0)) {
                  lVar9 = FUN_141bed070();
                  if ((*(int *)(lVar9 + 0x38) <= *(int *)(*(longlong *)(lVar8 + 0x10) + 0x38)) &&
                     (*(longlong *)
                       (*(longlong *)(*(longlong *)(lVar8 + 0x10) + 0x30) +
                       (longlong)*(int *)(lVar9 + 0x38) * 8) == lVar9 + 0x30)) {
                    iVar3 = *(int *)(lVar8 + 0xc);
                    if (iVar3 < iRam00000001461958d4) {
                      uVar10 = iVar3 >> 0x1f & 0xffff;
                      uVar5 = iVar3 + uVar10;
                      lVar9 = *(longlong *)
                               (lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                              (longlong)(int)((uVar5 & 0xffff) - uVar10) * 0x18;
                    }
                    else {
                      lVar9 = 0;
                    }
                    if ((*(uint *)(lVar9 + 8) >> 0x1d & 1) == 0) {
                      *(undefined1 *)(lVar8 + 0x2a0) = 9;
                    }
                  }
                }
              }
            }
          }
          if (pcStack_28 != (code *)0x0) {
            FUN_141ca4720(pcStack_28);
          }
        }
      }
    }
  }
  return;
}


