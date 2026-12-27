/** The name a dialog gives a saved system, read as it is typed. */
export function NameInput({
  label,
  value,
  disabled,
  onChange,
}: {
  label: string;
  value: string;
  disabled: boolean;
  onChange: (name: string) => void;
}) {
  return (
    <label className="browse-fact saved-name">
      <span className="k">{label}</span>
      <span className="edit-field edit-text">
        <input
          autoFocus
          required
          readOnly={disabled}
          value={value}
          onFocus={(e) => e.currentTarget.select()}
          onChange={(e) => onChange(e.currentTarget.value)}
        />
        <span className="edit-field-icon" aria-hidden="true">
          ✎
        </span>
      </span>
    </label>
  );
}
