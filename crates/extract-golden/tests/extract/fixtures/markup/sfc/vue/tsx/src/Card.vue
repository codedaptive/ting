<script lang="tsx">
import { defineComponent } from 'vue';
interface Props { label: string }
function renderLabel(p: Props) {
  return <span class="label">{p.label}</span>;
}
export default defineComponent({
  props: { label: String },
  setup(props) {
    const helper = (x: number): number => x * 2;
    return () => <div onClick={() => helper(1)}>{renderLabel(props as Props)}</div>;
  },
});
</script>
