// Requested: 1416162f0
// Entry: 1416162f0
// End: 141616866
// Status: ok

longlong FUN_1416162f0(longlong *param_1,undefined4 param_2,undefined8 param_3,undefined1 param_4,
                      longlong *param_5,longlong *param_6,undefined8 param_7,longlong param_8)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  short *psVar4;
  undefined1 uVar5;
  longlong lVar6;
  longlong lVar7;
  undefined8 uVar8;
  longlong lVar9;
  undefined8 *puVar10;
  int iVar11;
  int iVar12;
  undefined1 uStackX_10;
  longlong lStack_c8;
  int iStack_c0;
  int iStack_bc;
  longlong lStack_b8;
  longlong alStack_b0 [2];
  undefined1 auStack_a0 [24];
  undefined8 uStack_88;
  undefined8 uStack_80;
  undefined1 uStack_78;
  uint uStack_74;
  undefined1 auStack_70 [8];
  undefined1 auStack_68 [8];
  longlong *plStack_60;
  undefined1 auStack_50 [8];
  longlong *plStack_48;
  
  lVar6 = FUN_14361d840();
  lStack_b8 = lVar6;
  if (lVar6 != 0) {
    lVar7 = FUN_141ad0c00();
    if ((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar6 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8)
        == lVar7 + 0x30)) {
      lVar6 = FUN_14361d790(param_1);
      if (lVar6 == 0) {
LAB_14161638e:
        lVar6 = 0;
      }
      else {
        lVar7 = FUN_141ad2070();
        if ((*(int *)(*(longlong *)(lVar6 + 0x10) + 0x38) < *(int *)(lVar7 + 0x38)) ||
           (*(longlong *)
             (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) +
             (longlong)*(int *)(lVar7 + 0x38) * 8) != lVar7 + 0x30)) goto LAB_14161638e;
      }
      if ((param_8 == 0) || (lVar7 = FUN_143e002e0(), lVar7 == 0)) {
LAB_1416163be:
        if (((lVar6 != 0) && (*(longlong *)(lVar6 + 0x318) != 0)) &&
           (lVar7 = FUN_143e002e0(), lVar7 != 0)) {
          param_8 = *(longlong *)(lVar6 + 0x318);
          if (((*(int *)(lVar7 + 0x38) <= *(int *)(param_8 + 0x38)) &&
              (*(longlong *)(*(longlong *)(param_8 + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8)
               == lVar7 + 0x30)) && (param_8 != 0)) goto LAB_141616414;
        }
        if (*param_5 != 0) {
          FUN_141ca4720();
        }
        goto LAB_141616838;
      }
      if ((*(int *)(param_8 + 0x38) < *(int *)(lVar7 + 0x38)) ||
         (*(longlong *)(*(longlong *)(param_8 + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8) !=
          lVar7 + 0x30)) goto LAB_1416163be;
LAB_141616414:
      uVar8 = (**(code **)(*param_1 + 0x160))(param_1);
      lVar6 = func_0x000143a637b0(uVar8,0);
      if (lVar6 != 0) {
        lVar7 = FUN_141b6f910();
        if ((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar6 + 0x10) + 0x38)) &&
           (*(longlong *)
             (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) +
             (longlong)*(int *)(lVar7 + 0x38) * 8) == lVar7 + 0x30)) {
          func_0x000143a54c00(auStack_a0);
          uStack_88 = func_0x00014126d210(lVar6);
          uStack_78 = 1;
          uStack_80 = FUN_143398d10(lVar6);
          uStack_74 = uStack_74 | 0x40;
          if ((param_8 == 0) || (lVar7 = FUN_143e002e0(), lVar7 == 0)) {
LAB_1416164b1:
            param_8 = 0;
          }
          else if ((*(int *)(param_8 + 0x38) < *(int *)(lVar7 + 0x38)) ||
                  (*(longlong *)
                    (*(longlong *)(param_8 + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8) !=
                   lVar7 + 0x30)) goto LAB_1416164b1;
          uVar8 = (**(code **)(*param_1 + 0x160))(param_1);
          lVar7 = FUN_1436ebcb0(uVar8,param_8,0,0,auStack_a0);
          if (lVar7 != 0) {
            uVar5 = func_0x0001415c8f40(lVar6);
            *(undefined1 *)(lVar7 + 0x340) = uVar5;
            plVar3 = *(longlong **)(lVar7 + 0x228);
            uStackX_10 = (undefined1)param_2;
            if (plVar3 != (longlong *)0x0) {
              lVar9 = FUN_141aef960();
              if ((*(int *)(lVar9 + 0x38) <= *(int *)(plVar3[2] + 0x38)) &&
                 (*(longlong *)
                   (*(longlong *)(plVar3[2] + 0x30) + (longlong)*(int *)(lVar9 + 0x38) * 8) ==
                  lVar9 + 0x30)) {
                *(undefined8 *)(lVar7 + 0x3dc) = param_3;
                *(undefined1 *)((longlong)plVar3 + 0x5ed) = param_4;
                *(undefined1 *)((longlong)plVar3 + 0x5ec) = param_4;
                FUN_1417aa470(plVar3,uStackX_10);
                func_0x0001438b2da0(plVar3,*(undefined4 *)(lStack_b8 + 0x240));
                if ((int)param_6[1] < 2) {
                  FUN_141c51560(alStack_b0,&UNK_144ba6858,param_2,
                                *(undefined4 *)((longlong)plVar3 + 0x224));
                  FUN_140806200(plVar3 + 0x65,alStack_b0);
                  if (alStack_b0[0] != 0) {
                    FUN_141ca4720();
                  }
                }
                else {
                  FUN_140804c60(plVar3 + 0x65,param_6);
                }
                FUN_141af11c0(plVar3,plVar3 + 0x65);
                FUN_1417aa070(plVar3,param_3,1,0);
                func_0x0001417aa2b0(plVar3,param_7);
                func_0x0001438b2a10(plVar3,1);
                FUN_141af1db0(plVar3,1);
                if ((int)param_5[1] < 2) {
                  puVar10 = (undefined8 *)func_0x00014178f2a0(plVar3,auStack_70);
                  FUN_141a581c0(auStack_68,param_1,*puVar10);
                  FUN_141af1ab0(plVar3,auStack_68);
                  if (plStack_60 != (longlong *)0x0) {
                    LOCK();
                    plVar1 = plStack_60 + 1;
                    lVar9 = *plVar1;
                    *(int *)plVar1 = (int)*plVar1 + -1;
                    UNLOCK();
                    if ((int)lVar9 == 1) {
                      (**(code **)*plStack_60)(plStack_60);
                      LOCK();
                      piVar2 = (int *)((longlong)plStack_60 + 0xc);
                      iVar12 = *piVar2;
                      *piVar2 = *piVar2 + -1;
                      UNLOCK();
                      if (iVar12 == 1) {
                        (**(code **)(*plStack_60 + 8))(plStack_60,1);
                      }
                    }
                  }
                }
                else {
                  psVar4 = (short *)*param_5;
                  lStack_c8 = 0;
                  iStack_c0 = 0;
                  iStack_bc = 0;
                  if ((psVar4 != (short *)0x0) && (*psVar4 != 0)) {
                    lVar9 = -1;
                    do {
                      lVar9 = lVar9 + 1;
                    } while (psVar4[lVar9] != 0);
                    iVar11 = (int)lVar9 + 1;
                    iVar12 = 0;
                    if (0 < iVar11) {
                      FUN_140813ba0(&lStack_c8,iVar11);
                      iVar12 = iStack_c0;
                    }
                    iStack_c0 = iVar11 + iVar12;
                    if (iStack_bc < iStack_c0) {
                      FUN_1408136b0(&lStack_c8,iVar12);
                    }
                    FUN_141c6cfd0(lStack_c8,psVar4,(longlong)iVar11 * 2);
                  }
                  uVar8 = FUN_141ca4b90(auStack_50,&lStack_c8);
                  FUN_141af1ab0(plVar3,uVar8);
                  if (plStack_48 != (longlong *)0x0) {
                    LOCK();
                    plVar1 = plStack_48 + 1;
                    lVar9 = *plVar1;
                    *(int *)plVar1 = (int)*plVar1 + -1;
                    UNLOCK();
                    if ((int)lVar9 == 1) {
                      (**(code **)*plStack_48)(plStack_48);
                      LOCK();
                      piVar2 = (int *)((longlong)plStack_48 + 0xc);
                      iVar12 = *piVar2;
                      *piVar2 = *piVar2 + -1;
                      UNLOCK();
                      if (iVar12 == 1) {
                        (**(code **)(*plStack_48 + 8))(plStack_48,1);
                      }
                    }
                  }
                  if (lStack_c8 != 0) {
                    FUN_141ca4720();
                  }
                }
                uVar8 = (**(code **)(*plVar3 + 0x690))(plVar3,alStack_b0);
                FUN_141662620(*(undefined8 *)(lStack_b8 + 0x280),uStackX_10,uVar8);
                if (alStack_b0[0] != 0) {
                  FUN_141ca4720();
                }
              }
            }
            *(undefined1 *)(lVar7 + 0x3e4) = uStackX_10;
            iVar12 = *(int *)(lVar6 + 0x5d0);
            *(int *)(lVar6 + 0x5d0) = iVar12 + 1;
            if (*(int *)(lVar6 + 0x5d4) < iVar12 + 1) {
              FUN_1408133f0(lVar6 + 0x5c8,iVar12);
            }
            *(longlong *)(*(longlong *)(lVar6 + 0x5c8) + (longlong)iVar12 * 8) = lVar7;
            if (*param_5 != 0) {
              FUN_141ca4720();
            }
            if (*param_6 != 0) {
              FUN_141ca4720();
            }
            return lVar7;
          }
          if (*param_5 != 0) {
            FUN_141ca4720();
          }
          goto LAB_141616838;
        }
      }
      if (*param_5 != 0) {
        FUN_141ca4720();
      }
      goto LAB_141616838;
    }
  }
  if (*param_5 != 0) {
    FUN_141ca4720();
  }
LAB_141616838:
  if (*param_6 != 0) {
    FUN_141ca4720();
  }
  return 0;
}

