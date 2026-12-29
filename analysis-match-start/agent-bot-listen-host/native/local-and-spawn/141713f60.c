// Entry: 141713f60
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141713f60(undefined8 param_1,undefined8 param_2,longlong param_3,undefined1 *param_4)

{
  undefined1 auVar1 [16];
  uint uVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  longlong lVar6;
  undefined8 uVar7;
  longlong lVar8;
  uint uVar9;
  longlong *plVar10;
  float fVar11;
  undefined1 auStack_a8 [32];
  ulonglong uStack_88;
  longlong *plStack_78;
  longlong lStack_70;
  longlong lStack_68;
  float fStack_60;
  undefined1 auStack_58 [16];
  undefined1 *puStack_48;
  ulonglong uStack_40;
  
  uStack_40 = _DAT_146061e68 ^ (ulonglong)auStack_a8;
  puStack_48 = param_4;
  FUN_141531dd0(&plStack_78,param_1,param_2);
  if ((plStack_78 != (longlong *)0x0) && (lVar4 = FUN_143a80810(), lVar4 != 0)) {
    if ((*(int *)(lVar4 + 0x38) <= (int)plStack_78[7]) &&
       (((*(longlong *)(plStack_78[6] + (longlong)*(int *)(lVar4 + 0x38) * 8) == lVar4 + 0x30 &&
         (plStack_78 != (longlong *)0x0)) &&
        (FUN_141532670(&lStack_70,param_1,param_2), lStack_70 != 0)))) {
      lVar4 = 0;
      if ((plStack_78 == (longlong *)0x0) || (lVar5 = FUN_143a80810(), lVar5 == 0)) {
LAB_14171403e:
        plVar10 = (longlong *)0x0;
      }
      else if (((int)plStack_78[7] < *(int *)(lVar5 + 0x38)) ||
              (plVar10 = plStack_78,
              *(longlong *)(plStack_78[6] + (longlong)*(int *)(lVar5 + 0x38) * 8) != lVar5 + 0x30))
      goto LAB_14171403e;
      lVar5 = plVar10[0x23];
      if (lVar5 == 0) {
        (**(code **)(*plVar10 + 0x3a0))(plVar10);
        lVar5 = plVar10[0x23];
      }
      if (param_4[0x60] != '\0') {
        fVar11 = 0.0;
        if (lVar5 != 0) {
          lVar6 = FUN_141c1f560();
          if ((*(int *)(*(longlong *)(lVar5 + 0x10) + 0x38) < *(int *)(lVar6 + 0x38)) ||
             (*(longlong *)
               (*(longlong *)(*(longlong *)(lVar5 + 0x10) + 0x30) +
               (longlong)*(int *)(lVar6 + 0x38) * 8) != lVar6 + 0x30)) {
            lVar8 = FUN_141c1e5a0();
            lVar6 = *(longlong *)(lVar5 + 0x10);
            if ((*(int *)(lVar6 + 0x38) < *(int *)(lVar8 + 0x38)) ||
               (*(longlong *)(*(longlong *)(lVar6 + 0x30) + (longlong)*(int *)(lVar8 + 0x38) * 8) !=
                lVar8 + 0x30)) {
              uStack_88 = uStack_88 & 0xffffffffffffff00;
              FUN_143395380(lVar5,CONCAT71((int7)((ulonglong)lVar6 >> 8),1),auStack_58,&lStack_68);
              fVar11 = fStack_60 * 0.5;
            }
            else {
              fVar11 = *(float *)(*(longlong *)(lVar5 + 0x228) + 0x1e8) *
                       *(float *)(*(longlong *)(lVar5 + 0x228) + 0x468);
            }
          }
          else {
            fVar11 = *(float *)(*(longlong *)(lVar5 + 0x290) + 0x1e8) *
                     *(float *)(*(longlong *)(lVar5 + 0x290) + 0x468);
          }
        }
        auVar1._8_4_ = SUB164(*(undefined1 (*) [16])(param_3 + 0x10),8) + fVar11;
        auVar1._0_8_ = SUB168(*(undefined1 (*) [16])(param_3 + 0x10),0);
        auVar1._12_4_ = 0;
        *(undefined1 (*) [16])(param_3 + 0x10) = auVar1;
      }
      uStack_88 = 0;
      lVar5 = FUN_143612200(param_1,plStack_78,param_3,param_4[0x10]);
      if (lVar5 != 0) {
        lVar6 = FUN_143a80810();
        if ((*(int *)(lVar6 + 0x38) <= *(int *)(*(longlong *)(lVar5 + 0x10) + 0x38)) &&
           (*(longlong *)
             (*(longlong *)(*(longlong *)(lVar5 + 0x10) + 0x30) +
             (longlong)*(int *)(lVar6 + 0x38) * 8) == lVar6 + 0x30)) {
          iVar3 = *(int *)(lVar5 + 0xc);
          if (iVar3 < _DAT_1461958d4) {
            uVar9 = iVar3 >> 0x1f & 0xffff;
            uVar2 = iVar3 + uVar9;
            lVar6 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
                    (longlong)(int)((uVar2 & 0xffff) - uVar9) * 0x18;
          }
          else {
            lVar6 = 0;
          }
          if ((*(uint *)(lVar6 + 8) >> 0x1d & 1) == 0) {
            uVar7 = FUN_141c34850();
            lVar6 = func_0x000143397200(lVar5,uVar7);
            if (lVar6 == 0) {
LAB_141714244:
              lVar6 = 0;
            }
            else {
              lVar8 = FUN_141c34850();
              if ((*(int *)(*(longlong *)(lVar6 + 0x10) + 0x38) < *(int *)(lVar8 + 0x38)) ||
                 (*(longlong *)
                   (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) +
                   (longlong)*(int *)(lVar8 + 0x38) * 8) != lVar8 + 0x30)) goto LAB_141714244;
              *(longlong *)(lVar6 + 0x200) = lStack_70;
              *(undefined8 *)(lVar6 + 0x208) = param_2;
              FUN_1417116a0(lVar6,param_4[1]);
              FUN_141712080(lVar6,*param_4);
            }
            if (*(longlong *)(param_4 + 0x20) != 0) {
              plVar10 = (longlong *)(param_4 + 0x40);
              if (*(longlong **)(param_4 + 0x30) != (longlong *)0x0) {
                plVar10 = *(longlong **)(param_4 + 0x30);
              }
              lStack_68 = lVar5;
              uVar7 = (**(code **)(*plVar10 + 8))();
              (**(code **)(param_4 + 0x20))(uVar7,&lStack_68,param_3);
            }
            if (lVar5 != 0) {
              lVar8 = FUN_141c1f560();
              if ((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar5 + 0x10) + 0x38)) &&
                 (*(longlong *)
                   (*(longlong *)(*(longlong *)(lVar5 + 0x10) + 0x30) +
                   (longlong)*(int *)(lVar8 + 0x38) * 8) == lVar8 + 0x30)) {
                *(undefined1 *)(lVar5 + 0x570) = *param_4;
                if (*(longlong *)(param_4 + 8) != 0) {
                  iVar3 = *(int *)(*(longlong *)(param_4 + 8) + 0xc);
                  if (iVar3 < _DAT_1461958d4) {
                    uVar9 = iVar3 >> 0x1f & 0xffff;
                    uVar2 = iVar3 + uVar9;
                    lVar8 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
                            (longlong)(int)((uVar2 & 0xffff) - uVar9) * 0x18;
                  }
                  else {
                    lVar8 = 0;
                  }
                  if (((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) &&
                     (*(longlong *)(lVar5 + 0x7c0) != 0)) {
                    iVar3 = *(int *)(*(longlong *)(lVar5 + 0x7c0) + 0xc);
                    if (iVar3 < _DAT_1461958d4) {
                      uVar9 = iVar3 >> 0x1f & 0xffff;
                      uVar2 = iVar3 + uVar9;
                      lVar8 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
                              (longlong)(int)((uVar2 & 0xffff) - uVar9) * 0x18;
                    }
                    else {
                      lVar8 = 0;
                    }
                    if (((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) &&
                       (*(longlong *)(lVar5 + 0x7e0) != 0)) {
                      iVar3 = *(int *)(*(longlong *)(lVar5 + 0x7e0) + 0xc);
                      if (iVar3 < _DAT_1461958d4) {
                        uVar9 = iVar3 >> 0x1f & 0xffff;
                        uVar2 = iVar3 + uVar9;
                        lVar4 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
                                (longlong)(int)((uVar2 & 0xffff) - uVar9) * 0x18;
                      }
                      if ((*(uint *)(lVar4 + 8) >> 0x1d & 1) == 0) {
                        lVar4 = FUN_141acdb40();
                        if (((*(int *)(lVar4 + 0x38) <= *(int *)(*(longlong *)(lVar5 + 0x10) + 0x38)
                             ) && (*(longlong *)
                                    (*(longlong *)(*(longlong *)(lVar5 + 0x10) + 0x30) +
                                    (longlong)*(int *)(lVar4 + 0x38) * 8) == lVar4 + 0x30)) &&
                           (*(char *)(lVar5 + 0x978) == '\x03')) {
                          uVar2 = 3;
                          do {
                            iVar3 = func_0x0001416fe690(*(undefined8 *)(lVar5 + 0x7e0),uVar2 & 0xff)
                            ;
                            FUN_1416e5aa0(*(undefined8 *)(lVar5 + 0x7e0),uVar2 & 0xff,
                                          (uint)(byte)param_4[1] - iVar3,1);
                            uVar2 = uVar2 + 1;
                          } while ((int)uVar2 < 7);
                        }
                      }
                    }
                  }
                }
              }
            }
            FUN_14361b0d0(lVar5,param_3);
            if (lVar6 != 0) {
              FUN_141712080(lVar6,*param_4);
            }
            if (*(longlong *)(param_4 + 0x20) != 0) {
              plVar10 = (longlong *)(param_4 + 0x40);
              if (*(longlong **)(param_4 + 0x30) != (longlong *)0x0) {
                plVar10 = *(longlong **)(param_4 + 0x30);
              }
              (**(code **)(*plVar10 + 0x10))();
            }
            goto LAB_141714464;
          }
        }
      }
    }
  }
  if (*(longlong *)(param_4 + 0x20) != 0) {
    plVar10 = (longlong *)(param_4 + 0x40);
    if (*(longlong **)(param_4 + 0x30) != (longlong *)0x0) {
      plVar10 = *(longlong **)(param_4 + 0x30);
    }
    (**(code **)(*plVar10 + 0x10))();
  }
LAB_141714464:
  FUN_1443f1b00(uStack_40 ^ (ulonglong)auStack_a8);
  return;
}


