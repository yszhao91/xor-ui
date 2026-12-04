//! 原宿主接纳门：隐藏候选可接收窗口通知，但不能进入共享作者生命周期。
use super::super::*;
impl EditorWorkbench {
    /// 原source提交并同步旧Runtime后调用；构造已校验，无失败/撤销分支。
    /// 重复调用无副作用，不能将未commit的目的候选提前发布。
    pub fn activate_detached_host(&mut self) {
        if self.host_published {
            return;
        }
        self.host_published = true;
        self.set_size(self.size.0, self.size.1);
    }
}
