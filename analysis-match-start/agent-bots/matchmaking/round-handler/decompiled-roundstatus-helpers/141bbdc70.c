// Function: FUN_141bbdc70
// Entry: 141bbdc70
// Status: ok

void FUN_141bbdc70(longlong *param_1,undefined1 *param_2)

{
  longlong lVar1;
  undefined8 uVar2;
  undefined1 auStack_68 [8];
  undefined1 auStack_60 [16];
  longlong *plStack_50;
  int iStack_48;
  undefined4 uStack_44;
  undefined1 uStack_40;
  undefined1 uStack_3f;
  undefined1 uStack_3e;
  undefined1 auStack_38 [16];
  undefined1 auStack_28 [16];
  
  FUN_14165bf70(auStack_68);
  auStack_68[0] = *param_2;
  FUN_140825b80(auStack_60,param_2 + 8);
  if (&plStack_50 != (longlong **)(param_2 + 0x18)) {
    for (; iStack_48 != 0; iStack_48 = iStack_48 + -1) {
      if (*plStack_50 != 0) {
        FUN_141ca4720();
      }
      plStack_50 = plStack_50 + 2;
    }
    FUN_14142eb30(&plStack_50,*(longlong **)(param_2 + 0x18),*(undefined4 *)(param_2 + 0x20),
                  uStack_44,0);
  }
  uStack_40 = param_2[0x28];
  uStack_3f = param_2[0x29];
  uStack_3e = param_2[0x2a];
  FUN_140825b80(auStack_38,param_2 + 0x30);
  FUN_140825b80(auStack_28,param_2 + 0x40);
  lVar1 = *param_1;
  uVar2 = FUN_141f6db20(param_1,uRam00000001460b67a8);
  (**(code **)(lVar1 + 0x220))(param_1,uVar2,auStack_68);
  FUN_14165dab0(auStack_68);
  FUN_14165dab0(param_2);
  return;
}


